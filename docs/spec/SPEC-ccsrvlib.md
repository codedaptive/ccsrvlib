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

## 3. Crates

| Crate | Comes from | Holds |
|---|---|---|
| `db` | new, on PersistenceKit | Opening a tool's database in one order (busy timeout, checked WAL, then `BEGIN IMMEDIATE`), with open, version check and migration in one immediate transaction (a newer schema refused); every write transaction immediate; every database error propagated; an existing-database-only, read-only snapshot open; a refusal for databases on network or host-shared folders. Usable on its own, with no server crate. These need the PersistenceKit changes of section 3.1. |
| `daemon` | Ting's `server-host/daemon`, `supervise` and the generic lock-ownership and replacement logic of `control` | Starting, supervising and stopping a tool's server process; idle exit; replacement and upgrade that drain first (today's `stop_server` can cut off requests on Windows; the new one waits until no request is in flight) |
| `service` | new: Ting has no service install code (its server is started on demand by the relay) | Installing a tool's server as a user service and removing it, when a tool needs one |
| `lock` | Ting's `host-lock`, without its store use | One server per tool per user per machine |
| `ipc` | Ting's `server-host/local_ipc`, and the daemon hello and proxy version checks | Local socket transport between a tool's CLI or relay and its server, with a version handshake that refuses a mismatch with the exact upgrade to make |
| `mcp` | Ting's `server-host/http` and the generic part of `server-core/protocol` (tool registry, sessions) | The HTTP MCP layer: tool registration, sessions, and later MCP 2.0 tasks and notifications |
| `relay` | Ting's `server-host/proxy` (the persistent stdio relay, including `reach_server`, which starts a missing server and waits for it) and `cli-botlink` (the one-shot command) | The stdio relay for harnesses that cannot use HTTP MCP or MCP 2.0, and the one-shot client |

Every source file is under 150 lines with one function, as in every Code Chi tool. A tool that only needs a database
(Jin) depends on `db` alone.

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

- **One per machine.** `lock` makes sure a tool's server runs once per user per machine.
- **Install.** A tool's `install` uses `service` to register its server; its `uninstall` removes it. The database is
  kept unless `--purge` is given.
- **Upgrades drain.** A new binary is put in place by rename; the running server finishes its in-flight requests and
  restarts.
- **Starting on demand.** A tool's CLI or relay that finds its server not running (idle exit, or never started) starts
  it and waits for it, as Ting's `reach_server` does today. Only if that start fails does it report `<tool> server could
  not start: <cause>. Start it: <command>.` and do nothing else.
- **Version mismatch.** `ipc`'s handshake refuses an incompatible peer: `<tool> <a> cannot talk to <other> <b>. Upgrade
  <which> with <command>.`

## 5. Ting moves onto it

Ting's server crates today mix generic hosting with Ting's logic: `server-host` has `daemon`, `http`, `local_ipc`,
`proxy` and `supervise` next to `builder`, `control`, `engine`, `maintenance`, `housekeeping`, `hook` and
`pinned_open`, and depends on Ting's builder, store, watcher and index; `server-core` and `host-lock` depend on Ting's
store.

1. **Lift the generic parts.** `daemon`, `supervise`, `local_ipc`, `http`, `proxy`, the service install code,
   `cli-botlink` and the generic part of `server-core/protocol` (tool registry, sessions, protocol version) move into
   `ccsrvlib`'s crates, with every Ting dependency removed from them. Ting's index gate, savings and tool dispatch in
   `server-core/protocol`, the tool dispatch in `server-host/protocol` and the daemon's pinned-engine logic stay in
   Ting. The hosting and relay crates take the tool's identity and release version as explicit parameters (Ting's
   `server_info.rs` and `reach_bot_server.rs` read `CARGO_PKG_VERSION`, which would become `ccsrvlib`'s version after
   the move). Ting's `store` crate stays as it is, on PersistenceKit directly; `db` is for tools that start new.
   `lock` takes only `host-lock`'s one-server lock (with its process-start-time check);
   its per-index writer locks stay in Ting.
2. **Ting's server is rebuilt** on those crates. Ting's own folders (`builder`, `control`, `engine`, `maintenance`,
   `housekeeping`, `hook`, `pinned_open`) stay in Ting as Ting's logic, run inside Ting's server as today. Ting's
   behaviour, commands, MCP tools and index stay exactly as they are.
3. **Done** when every `ccting` command and MCP tool behaves as before, on macOS, Linux and Windows, with no Ting code
   in `ccsrvlib` and no server code in Ting's logic crates.

## 6. Testing: the hard boundary

- Every promise in sections 3 and 4 is tested in the `ccsrvlib` repository.
- A tool's own tests never test `ccsrvlib`'s promises; they test the tool's logic and its own wiring.
  Generic database promises (concurrency, migration, timeouts) are tested here; a tool tests its own use of its
  tables.
- Tests follow the Code Chi test rule: a test declares the files it compiles, and Jin decides what runs.
