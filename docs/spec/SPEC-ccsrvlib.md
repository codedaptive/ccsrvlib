# SPEC: ccsrvlib, the shared server library for Code Chi tools


## 1. What it is

`ccsrvlib` is one repository of Rust crates holding the infrastructure every Code Chi tool needs to run a server or
keep a database. It holds no program logic. Each tool builds its own server (if it needs one) from these crates and
keeps all of its own logic in its own code. It is made the way ccvcslib is made: a shared library with its own
releases, used by every tool.

Three layers in every tool's code:

```
agent ──MCP──> tool's server (built from ccsrvlib crates)
                  └── tool's own logic (Ting's index, Jin's selection)
                        └── ccsrvlib's database crate ──> the tool's own database
```

## 2. Decisions

1. **Infrastructure only.** Process lifecycle, locks, IPC, the MCP layer, the stdio relay and database access. No
   tool's logic is ever in `ccsrvlib`.
2. **One server process per tool that needs one.** Ting needs one, because its watcher and index builder run all the
   time. Jin does not need one yet (see the Jin 2.0 spec). There is no shared hub process; tools can be merged into one
   process later because they share these crates.
3. **Tools never read each other's databases.** A tool that needs another tool's knowledge asks through that tool's
   command or MCP server (for example Ting asks `ccjin tests-for <files> --json` for a blast radius). A tool works
   when another tool is missing or down.
4. **MCP tasks and notifications** ("MCP 2.0" here; for example "indexing, I will notify you when your query can run")
   are implemented once, in `ccsrvlib`'s MCP crate, straight after the basics work; the MCP specification revision that
   defines them is named when they are built. Harnesses without them use the stdio relay.
5. **Built on the moot SDK** where a kit fits: PersistenceKit for the database.
6. **Hard contract boundary.** Everything `ccsrvlib` promises is tested in the `ccsrvlib` repository and nowhere else.

### 2.1 What decision 4 still lacks

Measured against `ccsrv-reference-server` (section 5). These are gaps, not built and not scheduled:

- **No message from server to client outside a reply.** A session is a `LineHandler`: one message in, at most one
  reply out. The HTTP transport answers `GET` with 405 and opens no event stream, and the relay only passes lines
  through the handler, so a server cannot send a notification, progress or a request of its own on either transport.
- **No tasks.** There is no task identity, status, polling or later result retrieval. A long tool call holds its
  request open until it finishes.
- **Tasks and the drain.** A drain counts open requests and cuts them after `drain_limit + cancel_grace`
  (ADR 0003). A task that outlives its request would need its own rule for upgrades (finish, persist or refuse
  before the drain), which is decided when tasks are built.
- **No protocol revision named.** The MCP revision that defines tasks and notifications is named when they are
  built, as decision 4 says.

## 3. Crates

A tool depends on six crates. Five of them are facades: each re-exports small part crates and holds no code of its
own (ADR 0001). A tool names the facade; the parts are how the facade is built.

| Crate | Parts it re-exports | Holds |
|---|---|---|
| `ccsrv-db` | none (its own code) | Opening a tool's database in one order (busy timeout, checked WAL, then `BEGIN IMMEDIATE`), with open, version check and migration in one immediate transaction (a newer schema refused); every write transaction immediate; every database error propagated; an existing-database-only, read-only snapshot open; a refusal for databases on network or host-shared folders. Usable on its own, with no server crate. It re-exports `persistence_kit`, so a tool names kit types (for example `InstallKeyBackup`) through `ccsrv_db`. These need the PersistenceKit changes of section 3.1. |
| `ccsrv-daemon` | `ccsrv-host`, `ccsrv-hello` (server side), `ccsrv-identity`, `ccsrv-install`, `ccsrv-server-lock`, `ccsrv-state`, `ccsrv-stop`, `ccsrv-supervise` | Starting, supervising and stopping a tool's server process; the one-server lock per tool per user per machine (`ccsrv-server-lock`); the state dir; the install-change watch; idle exit; replacement and upgrade that drain first; answering `server/stop` (`ccsrv-stop`'s `answer_stop_request`, section 4) |
| `ccsrv-lock` | `ccsrv-lockfile`, `ccsrv-owner-only` (Windows) | Pid lock files with atomic stale-lock takeover, and owner-only security for the files, folders and pipes a server creates |
| `ccsrv-ipc` | `ccsrv-local`, `ccsrv-pipes`, `ccsrv-ready` | Local socket (Unix) or named pipe (Windows) transport between a tool's CLI or relay and its server |
| `ccsrv-mcp` | `ccsrv-http`, `ccsrv-http-server`, `ccsrv-sessions` | The HTTP MCP layer on 127.0.0.1: the recorded port, sessions, and later MCP 2.0 tasks and notifications |
| `ccsrv-relay` | `ccsrv-link`, `ccsrv-parent`, `ccsrv-reach` | The stdio relay for harnesses that cannot use HTTP MCP or MCP 2.0, including `reach_server`, which starts a missing server and waits for it, and `stop_server`, which stops a running one (section 4) |

`ccsrv-process` (process liveness and start time) serves the lock parts; `ccsrv-testkit` is for tests only. The
version handshake (`ccsrv-hello`) is used through `ccsrv-daemon` on the server side and `ccsrv-relay` on the client
side. The workspace dependency `ccsrv-drain` points to `crates/ccsrv-drain`. Registering a tool's server as a
platform service is not here: it is ccutillib's (section 4.1).

`ccsrv-sessions` generates an HTTP session ID by filling 16 bytes with `getrandom` on the supported platforms,
including Windows, and encoding them as 32 lowercase hexadecimal characters. Failure to obtain randomness returns an
I/O error.

Not yet in `ccsrvlib`, inventoried for review and not lifted (ADR 0001): from Ting's `server-core/protocol`, the
generic tool registry, tool call and result types, error replies and protocol version (Ting's index gate, CLI
commands, building notes, fresh sync and savings stay Ting's); from Ting's `cli-botlink`, the one-shot call over
socket or HTTP (Ting's arguments and verbs stay Ting's).

Every source file is under 150 lines with one function, as in every Code Chi tool. A tool that only needs a database
(Jin) depends on `ccsrv-db` alone.

### Reference tool server

`crates/ccsrv-reference-server` is a non-published example composing the daemon, IPC, MCP, relay and database
facades. Its binary accepts `ccsrv-reference-server <tool> <serve|relay|stop>`. A tool name starts with a lowercase
ASCII letter and otherwise contains lowercase ASCII letters, digits or hyphens. Its environment prefix is the name
in uppercase with hyphens changed to underscores; `<PREFIX>_STATE_DIR` overrides the state directory.

The server opens `<state>/state.db` and records each start, serves MCP over HTTP and local IPC, and uses a shared
drain for both. Its relay starts a missing server and can replace an older release. On stop, the example waits up to
30 seconds for requests, allows five seconds of cancellation grace, stops HTTP, then stops the daemon with a
two-second socket close wait. The example's `hello` tool reports its process, state and database; `wait` answers
when draining starts. Different tool names have separate state and product-named key backups.

### Database encryption and install-key backup

`Db::open(path, schema, mode, &options)` requires `DbOptions::new(product)`. Construct the product with
`ProductName::new`: it must contain at least one character, all lowercase ASCII letters, digits or hyphens;
invalid names return `DbError::KeyBackup`. `DbError` is non-exhaustive: matches outside `ccsrv-db` must allow for
additional variants.

The default encryption option is `DbEncryption::FileDecides`. Unless overridden with
`DbOptions::with_install_key_backup`, its install-key backup is product-named: on non-Windows systems,
`<HOME>/.<product>-key-backup`; on Windows, registry subkey `Software\Codedaptive\<product>\InstallKeyBackup`.
On non-Windows systems an unset, empty or non-absolute `HOME` returns `DbError::KeyBackup`. The public
`product_key_backup` function derives the same location from a product and supplied home value.

`DbOptions::with_encryption(DbEncryption::Off)` selects plaintext operation and ignores the backup override. It
does not consult `HOME` or select an install-key backup. Before opening, it returns `DbError::EncryptionOff` if
anything occupies `db.key` in the database's parent folder, including a dangling link, or if the database file is
not plaintext SQLite. An absent or empty file is permitted. A concurrent creation of `db.key` after this check can
still cause PersistenceKit to load a key; eliminating that race requires an off mode in PersistenceKit.

### 3.1 PersistenceKit changes `db` needs

PersistenceKit cannot give `db`'s guarantees today: `SqliteStorage::new` always creates the database; it discards the
busy-timeout result and does not verify that WAL took effect (`sqlite.rs` around lines 1021–1027); `apply_schema` runs
its statements outside a transaction; a failed schema-version query reads as version 0 (around line 1446); there is no
read-only or existing-only open and no general read-only snapshot (a specialised one exists around lines 1383–1404);
and it pins `libsqlite3-sys` 0.28, whose bundled SQLite 3.39.4 has the write-ahead-log reset concurrency bug. These are
fixed in PersistenceKit itself: an open that does not create; checked
busy timeout and WAL; open, version check and migration in one immediate transaction; propagated errors; a read-only
snapshot transaction (as a new, non-creating entry point; `SqliteStorage::new` is unchanged); a configurable,
checked `synchronous` setting (Jin uses `FULL`, with `fullfsync` on macOS, since `FULL` alone does not survive a power
cut there; the kit hardcodes `NORMAL` today, `sqlite.rs` line 1023); a schema-version re-check inside each write
transaction; and a SQLite version with the write-ahead-log reset fix (or a verified backport; a plain-SQLite build
option is the simplest route). `ccsrvlib` does
not work around the kit. Ting's `store`, which uses PersistenceKit directly,
gets the same fixes when it moves to the fixed version.

## 4. Behaviour every tool gets

- **One per machine.** `ccsrv-daemon`'s server lock makes sure a tool's server runs once per user per machine, so a
  registered service and an on-demand start never both serve.
- **Install.** A tool's `install` hands ccutillib the plain values of section 4.1; ccutillib wires the clients and
  registers the service. `uninstall` runs in the order of section 4.1. The database is kept unless `--purge` is given.
- **Upgrades drain.** A new binary is put in place by rename; the running server finishes its in-flight requests and
  exits, and the next start runs the new binary: the service manager when a service is registered, else the next
  CLI or relay call (ADR 0003).
- **Starting on demand.** A tool's CLI or relay that finds its server not running (idle exit, or never started) starts
  it and waits for it, as Ting's `reach_server` does today. Only if that start fails does it report `<tool> server could
  not start: <cause>. Start it: <command>.` and do nothing else.
- **Version mismatch.** The handshake (`ccsrv-hello`) refuses an incompatible peer: `<tool> <a> cannot talk to
  <other> <b>. Upgrade <which> with <command>.`
- **Stopping a server, older releases included.** `server/stop` is one JSON-RPC method whose request and reply are
  defined once in `ccsrv-hello`. On the server, the tool passes each line to `answer_stop_request`, which answers
  `server/stop` and sets the stop flag the tool reads; the socket host never reads a tool's messages. The helper is
  re-exported by `ccsrv-daemon`. On the client, `ccsrv-relay` re-exports `stop_server`: it connects, checks the
  server hello against a caller-supplied predicate, sends the caller's hello and `server/stop`, and returns `true`
  only when the old lock no longer names that process and the old process is gone, by one caller-supplied deadline.
  It returns `false` if no matching server is found. Failures distinguish an unsupported stop method, no reply by
  the deadline, and an acknowledged stop that did not complete. There is no signal fallback: the unsupported-method
  message names the version and pid and tells the user to use that release's own stop command. Release 1.2.0 is the
  first with `server/stop`, so it is the oldest release a later one can replace this way.

### Drain handle

`ccsrv-drain` provides `Drain`, `DrainGuard`, `DrainEnd` and `CloseReason`; these types are also re-exported by
`ccsrv-host`, `ccsrv-http-server` and `ccsrv-daemon`. A server can share clones of one `Drain` between its socket
and HTTP listeners. `BoundServer::serve` and `start_http_listener` take that handle. The tool calls
`Drain::stop(drain_limit, cancel_grace)` with its chosen durations; starting a listener does not itself call `stop`.
`Drain::cancel_grace()` returns `None` before `stop` and the supplied grace duration after it starts.

A drain counts requests, not open sessions. `enter()` returns a guard for an accepted request, or `None` once draining
begins. Dropping the guard ends the count; its `is_cancelled()` reports when the drain limit has expired. Socket
handlers must call `enter()` for their requests; the HTTP server does so per request. `serve_connection` associates
entries on its serving thread with a registered connection and calls its closer when appropriate. To attribute a
worker thread's guard to that connection, call `on_this_connection()` on the serving thread and pass the returned
handle to the worker. Its bound connection takes precedence over a nested serving connection. At drain start idle
registered connections close, and the accept loops stop accepting. Connections that become idle during the drain
close when their last guard drops. A socket connection that starts serving after draining begins gives the handler at
most one request line, then closes; the handler is responsible for refusing that request.

`stop` waits up to the drain limit for counted requests. If they finish it returns `DrainEnd::Drained`. Otherwise it
sets cancellation and calls the remaining connection closers with `CloseReason::Limit`, then waits up to the cancel
grace. It returns `Cancelled` if the requests finish, or calls remaining closers with `Cut` and returns `Cut`.
Cancellation is observable through guards; socket handlers supply their own response to it. The HTTP server refuses
requests admitted after draining starts with 503, `Retry-After: 1` and `Connection: close`. At the limit a separate
closer waits for the reply lock, attempts a 503 for an unanswered in-flight response, then closes the connection. A
response already being written can finish; if a counted request remains at the end of the cancel grace, `Cut` closes
the connection even if the write is stuck. Closing a connection does not force a tool handler to stop running.

For socket clients, `HostDaemon::stop(close_wait)` takes a tool-supplied close wait; `close_clients(close_wait)`
closes clients in parallel with a separate wait window for each. A bounded close shuts the write side, waits for the
peer to read, then shuts both sides, even when the wait expires or fails. The host's `Cut` closer uses the drain's
cancel grace as its close window and normally performs that close on a separate thread. On Windows the peer-read wait
uses `FlushFileBuffers` on a helper thread and is bounded by the deadline; on Unix it returns immediately. The wait
is best-effort, not a guarantee that a client receives a complete reply.

The tool calls `HttpListener::stop` as soon as `Drain::stop` returns; the listener stop shuts its sockets rather than
waiting on writers. Worker-thread guards are ADR 0004.

### 4.1 The contract with ccutillib (agreed with ccutillib, 2026-12-23)

`ccsrvlib` owns the server: building, starting, running and stopping it. ccutillib (its SPEC §3.2, §3.5) owns client
entries and registering and unregistering the platform service. ccutillib links no `ccsrvlib` crate and never reads
or changes a tool's state dir; the tool passes it these plain values:

| Value | Meaning |
|---|---|
| Name | `ToolId.name`, lowercase; used verbatim as the client entry key |
| Binary | The absolute, canonical path of the tool's binary |
| Stdio command | `<binary> <relay arguments>`; the tool names the arguments (Ting: `serve --mcp`) |
| HTTP address | `http://127.0.0.1:<port>/mcp`; the tool gets `<port>` from `pick_free_port` |
| Service command | `<binary> <server arguments>`, with `<PREFIX>_DAEMON_INTERNAL=1`, `<PREFIX>_LOGIN_SERVICE=1` and `<PREFIX>_STATE_DIR=<state dir>` |
| Service name | `com.codedaptive.<name>` (launchd), `<name>.service` (systemd user). No Windows service yet |

- **State dir:** `<PREFIX>_STATE_DIR`, else `$XDG_STATE_HOME/<name>` when that is absolute, else
  `~/.local/state/<name>`.
- **Version:** the server sends first one JSON line, `{"<name>": "<version>", "pid": n, "socketPath": "...",
  "protocol": 1}`. A client pipes only to the exact same version; an older server is replaced; any other is refused.
  ccutillib checks no version.
- **Port:** `<state>/http-port` is recorded once and never rewritten; a restart binds the same port. When another
  program holds it, the server logs that HTTP is off and keeps serving on its socket; it never picks another port
  itself, because every client entry names the recorded one.
- **Uninstall order:** ccutillib removes the client entries, then unregisters the service; then the tool stops its
  server; only `--purge`, done by the tool, deletes the state dir.

## 5. Ting moves onto it

Ting's server crates today mix generic hosting with Ting's logic: `server-host` has `daemon`, `http`, `local_ipc`,
`proxy` and `supervise` next to `builder`, `control`, `engine`, `maintenance`, `housekeeping`, `hook` and
`pinned_open`, and depends on Ting's builder, store, watcher and index; `server-core` and `host-lock` depend on Ting's
store.

1. **Lift the generic parts.** `daemon`, `supervise`, `local_ipc`, `http`, `proxy`, `cli-botlink` and the generic part of `server-core/protocol` (tool registry, sessions, protocol version) move into
   `ccsrvlib`'s crates, with every Ting dependency removed from them. Ting's index gate, savings and tool dispatch in
   `server-core/protocol`, the tool dispatch in `server-host/protocol` and the daemon's pinned-engine logic stay in
   Ting. The hosting and relay crates take the tool's identity and release version as explicit parameters (Ting's
   `server_info.rs` and `reach_bot_server.rs` read `CARGO_PKG_VERSION`, which would become `ccsrvlib`'s version after
   the move). Ting's `store` crate stays as it is, on PersistenceKit directly; `db` is for tools that start new.
   `ccsrv-server-lock` takes only `host-lock`'s one-server lock (with its process-start-time check);
   its per-index writer locks stay in Ting. Ting's service install code (`cli-host/src/install/service`) goes to
   ccutillib, not here.
2. **Ting's server is rebuilt** on those crates. Ting's own folders (`builder`, `control`, `engine`, `maintenance`,
   `housekeeping`, `hook`, `pinned_open`) stay in Ting as Ting's logic, run inside Ting's server as today. Ting's
   behaviour, commands, MCP tools and index stay exactly as they are.
3. **Done** when every `ccting` command and MCP tool behaves as before, on macOS (Apple Silicon, arm64), Linux and Windows, with no Ting code
   in `ccsrvlib` and no server code in Ting's logic crates.

Before Ting moves, `ccsrv-reference-server` (a program, `publish = false`, depended on by no tool) shows the
composition Ting will use: one binary that runs any named example tool with `<tool> serve`, `relay` and `stop`,
built only from the facades `ccsrv-daemon`, `ccsrv-mcp`, `ccsrv-relay` and `ccsrv-ipc` and from `ccsrv-db`, and
stopping in the order of ADR 0003. The crate also builds `ccsrv-reference-server-probe`, which runs the same
code with version `1.1.0` for replacement tests; the main binary uses its package version. The supplied version
is used for the handshake and MCP initialize response.

## 6. Testing: the hard boundary

- Every promise in sections 3 and 4 is tested in the `ccsrvlib` repository.
- A tool's own tests never test `ccsrvlib`'s promises; they test the tool's logic and its own wiring.
  Generic database promises (concurrency, migration, timeouts) are tested here; a tool tests its own use of its
  tables.
- Tests follow the Code Chi test rule: a test declares the files it compiles, and Jin decides what runs.
- `ccsrv-reference-server`'s integration tests are the end-to-end tests of the composition, on isolated temporary
  state: a client initializes over HTTP and over the relay; a call in flight across a drain-first replacement is
  answered and the next call reaches the new process and probe version; a relay replaces an older release; and two
  tools share no state dir, lock, port, key backup or database. The Unix draining-refusal test also covers the
  socket's `-32000` call-again error and the absence of a reply to a notification. On Windows the replacement
  test renames the running executable aside before renaming the new binary into place.

## 7. Test commands

Tests run through Make; Jin is off (ADR 0002).

- `make test GROUP=unit|integration|all` runs the workspace's tests of that group: `unit` the library tests,
  `integration` the `tests/` targets, `all` both. The group comes from `GROUP` (default `unit`).
- `make test-one DIR=<dir>` runs one target. `DIR` is `.` or `crates` (the workspace), `crates/<c>` (one crate), or
  `crates/<c>/tests/<f>.rs` (one test file). Its group comes from `CLASS` when that is `unit`, `integration` or
  `all`, else `CODETEAM_TEST_GROUP`, else `GROUP`, else `unit`.
- A run that passes no test fails (exit 1). The one exception: `make test-one DIR=<zone>/rust` for the zone in
  `CODETEAM_ZONE`, when that folder does not exist, reports that the zone has no tests and exits 0.
- A `DIR` that does not exist, names no crate, is inside a crate other than a `crates/<c>/tests/<f>.rs` file, or is
  none of the forms above exits 2, as does an unknown group.
