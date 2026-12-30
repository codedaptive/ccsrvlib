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

For a Rust 2021 or later project, add the server library from crates.io:

```toml
[dependencies]
ccsrvlib = "1.1.2"
```

Import the parts your tool needs. These five modules re-export the stable server crates without adding any logic:

```rust
use ccsrvlib::{daemon, ipc, lock, mcp, relay};
```

The registry release includes the server components, not the database. `ccsrv-db` depends on the Git-only PersistenceKit and is available separately from the stable tag:

```toml
[dependencies]
ccsrv-db = { git = "https://github.com/codedaptive/ccsrvlib", tag = "v1.1.2" }
```

`ccsrv-testkit` is private and used only for development. The reference server example and later development APIs are not part of 1.1.2.

## What it gives a tool

- **One per machine.** A tool's server runs once per user per machine. A second start finds the first one instead of racing it.
- **Starting on demand.** A tool's command or relay that finds no server running starts one and waits for it. Only if the start fails does it report the cause and the exact command to start it.
- **Upgrades drain.** The new binary is put in place by rename. The running server finishes its in-flight requests and then restarts.
- **Version handshake.** An incompatible client and server refuse each other, and the refusal names the one to upgrade and the command that upgrades it.
- **A database opened one way.** `ccsrv-db` opens through the moot SDK's PersistenceKit, always in the same order:
  1. it sets a busy timeout;
  2. it checks that write-ahead logging is on;
  3. it opens, checks the schema version and migrates in one immediate transaction, and refuses a newer schema.

  Every write is an immediate transaction, every database error reaches the caller, and there is a read-only snapshot open that never creates a database.

Tools never read each other's databases. A tool that needs another tool's knowledge asks through that tool's command or MCP server, so each tool keeps working when another is missing.

## Documentation

- [docs/spec/SPEC-ccsrvlib.md](docs/spec/SPEC-ccsrvlib.md): the specification. It covers what each crate holds and what every tool gets.

## The Code Chi family

ccsrvlib is shared by the Code Chi tools: Ting (code intelligence), Jin (tests by level), Tao (change rules), Wuji (landing) and Xiu (edits). Its sibling, [ccvcslib](https://github.com/codedaptive/ccvcslib), answers every git question those tools ask.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). Security reports go to the address in [SECURITY.md](SECURITY.md).

## License

MIT. See [LICENSE](LICENSE) and [NOTICE](NOTICE).

### LICENSE

```text
MIT License

Copyright (c) 2026 codedaptive

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

### NOTICE

```text
Code Chi server library (ccsrvlib)

The Code Chi server library is distributed under the MIT License; see LICENSE.

ccsrv-db opens databases through PersistenceKit from the moot SDK (MIT), fetched by Cargo at a pinned tag.
Other third-party crates are fetched by Cargo under their own licenses, listed in Cargo.lock.
```
