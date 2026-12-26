<img src="docs/assets/ccsrvlib-hero.png" alt="Code Chi ccsrvlib. Local servers and storage." width="100%">

<div align="center">

# Code Chi server library (ccsrvlib)

### The parts a Code Chi tool's server and database are built from. No tool's logic.

</div>

A developer tool that runs beside coding agents ends up needing the same infrastructure as every other one:

- one server per user per machine;
- starting that server on demand, and upgrading it without cutting off a request in flight;
- a local socket with a version handshake;
- an MCP endpoint, and a stdio relay for harnesses that cannot speak HTTP;
- a database opened the same safe way every time.

ccsrvlib holds that infrastructure once, as small Rust crates. A tool builds its own server from the crates it needs and keeps all of its own logic in its own code. A tool that only needs a database depends on `ccsrv-db` alone.

[![release](https://img.shields.io/github/v/tag/codedaptive/ccsrvlib?label=release&color=success)](https://github.com/codedaptive/ccsrvlib/tags)
![platforms](https://img.shields.io/badge/platforms-macOS%20%7C%20Linux%20%7C%20Windows-blue)
![license](https://img.shields.io/badge/license-MIT-success)

## Install

Pin a tag (a tagged version never changes):

```toml
[dependencies]
ccsrv-db = { git = "https://github.com/codedaptive/ccsrvlib", tag = "v1.0.0" }
```

Name each crate you use the same way. You need Rust 2021 edition or later.

## What it gives a tool

- **One per machine.** A tool's server runs once per user per machine. A second start finds the first one instead of racing it.
- **Starting on demand.** A tool's command or relay that finds no server running starts one and waits for it. Only if the start fails does it report the cause and the exact command to start it.
- **Upgrades drain.** The new binary is put in place by rename. The running server finishes its in-flight requests and then restarts.
- **Version handshake.** An incompatible client and server refuse each other, and the refusal names the one to upgrade and the command that upgrades it. Tools can use the daemon and relay stop helpers to replace an older server that supports `server/stop`; release 1.2.0 is the replacement floor. For older releases, use that release's own stop command.
- **A database opened one way.** `ccsrv-db` opens through the moot SDK's PersistenceKit, always in the same order:
  1. it sets a busy timeout;
  2. it checks that write-ahead logging is on;
  3. it opens, checks the schema version and migrates in one immediate transaction, and refuses a newer schema.

  Every write is an immediate transaction, every database error reaches the caller, and there is a read-only snapshot open that never creates a database. `Db::open` takes `DbOptions` with a validated product name: install-key backups default to a product-specific location and can be overridden per database. Explicit encryption-off opens plaintext and refuses an occupied `db.key` or a non-plaintext file; see the [database encryption and backup contract](docs/spec/SPEC-ccsrvlib.md#database-encryption-and-install-key-backup) for details and the concurrent-key caveat.

Tools never read each other's databases. A tool that needs another tool's knowledge asks through that tool's command or MCP server, so each tool keeps working when another is missing.

## Reference server

The non-published `crates/ccsrv-reference-server` example combines the server, MCP, relay and database facades.
Run its binary as `ccsrv-reference-server <tool> serve`, `ccsrv-reference-server <tool> relay`, or
`ccsrv-reference-server <tool> stop`. Tool names start with a lowercase ASCII letter and contain only lowercase
ASCII letters, digits and hyphens. The relay starts a missing server; the server offers HTTP and local IPC and drains
in-flight requests on stop. See the [reference server specification](docs/spec/SPEC-ccsrvlib.md#reference-tool-server)
for state and example tool details. The example does not yet support server-initiated messages or MCP tasks;
these are [documented gaps](docs/spec/SPEC-ccsrvlib.md#21-what-decision-4-still-lacks), not scheduled features.

## Documentation

- [docs/spec/SPEC-ccsrvlib.md](docs/spec/SPEC-ccsrvlib.md): the specification. It covers what each crate holds and what every tool gets.

## The Code Chi family

ccsrvlib is shared by the Code Chi tools: Ting (code intelligence), Jin (tests by level), Tao (change rules), Wuji (landing) and Xiu (edits). Its sibling, [ccvcslib](https://github.com/codedaptive/ccvcslib), answers every git question those tools ask.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). Security reports go to the address in [SECURITY.md](SECURITY.md).

## License

MIT. See [LICENSE](LICENSE) and [NOTICE](NOTICE).
