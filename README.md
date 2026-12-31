<img src="docs/assets/ccsrvlib-hero.png" alt="Code Chi ccsrvlib. Local servers and storage." width="100%">

<div align="center">

# Code Chi server library (ccsrvlib)

### Local servers and storage for Rust developer tools

</div>

`ccsrvlib` lets a command-line tool and coding agents share a local server. It provides server discovery, version checks, local communication and Model Context Protocol (MCP) support. Your tool supplies the request handlers and decides when to start or replace the server.

Each tool runs independently, with its own state directory and optional database. A tool that only needs storage can use `ccsrv-db` without the server library.

[![release](https://img.shields.io/github/v/tag/codedaptive/ccsrvlib?label=release&color=success)](https://github.com/codedaptive/ccsrvlib/tags)
![platforms](https://img.shields.io/badge/platforms-macOS%20%7C%20Linux%20%7C%20Windows-blue)
![license](https://img.shields.io/badge/license-MIT-success)

## Install

From your Rust project, add the [server library](https://crates.io/crates/ccsrvlib):

```sh
cargo add ccsrvlib
```

For local storage, add the [database library](https://crates.io/crates/ccsrv-db) separately:

```sh
cargo add ccsrv-db
```

## Server modules

Import the modules your tool needs from `ccsrvlib`:

```rust
use ccsrvlib::{daemon, ipc, lock, mcp, relay};
```

| Module | Use it to |
| --- | --- |
| `daemon` | Host the server, manage its state directory and drain requests during shutdown. |
| `ipc` | Communicate over local sockets or named pipes. |
| `lock` | Coordinate access to shared resources. |
| `mcp` | Register tools and handle MCP sessions over HTTP. |
| `relay` | Find a server, connect to it and relay messages for clients that use standard input and output. |

## How a client reaches the server

A command or relay looks in the tool's per-user state directory for a running server. A lock prevents competing launches from taking ownership of the same directory. The client checks the server's version before sending requests.

If no server answers, the library can call your tool's startup function and wait for a connection. If an older server answers, your tool decides whether to replace it. A version mismatch that cannot be resolved is reported to the caller.

During shutdown, the server can give active requests time to finish. If the drain deadline expires, cancellation begins. Connections still active after the grace period are closed.

## Local storage

`ccsrv-db` uses PersistenceKit through `ccstorlib`. Choose a path on a local filesystem and supply the schema your tool expects.

- **Write** can initialize a new database. Writes run in immediate transactions.
- **Read-only** opens an existing database without creating one.
- **Schema compatibility** is checked on open. The library refuses older or newer schemas rather than migrating them automatically.

To use another tool's data, call its command or MCP server instead of opening its database.

## Documentation

- [Server API](https://docs.rs/ccsrvlib/) and [database API](https://docs.rs/ccsrv-db/)
- [Library specification](docs/spec/SPEC-ccsrvlib.md)

## The Code Chi family

| Product | Role |
| --- | --- |
| Ting | Code intelligence |
| Jin | Test selection by level |
| Tao | Rules for code changes |
| Wuji | Landing changes |
| Xiu | Editing code |
| [ccvcslib](https://github.com/codedaptive/ccvcslib) | Shared Git operations |
| [ccsrvlib](https://github.com/codedaptive/ccsrvlib) | Local servers and storage |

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

ccsrv-db uses PersistenceKit through ccstorlib, the public Rust SDK distribution for MOOTx01. See ccstorlib’s own license and notices.
Other third-party crates are fetched by Cargo under their own licenses, listed in Cargo.lock.
```
