---
version: v0.1
status: accepted
date: 2026-12-23
---

# ADR 0001: Facade crates over small parts, and service registration in ccutillib

## Context

The first spec named seven crates (`db`, `daemon`, `service`, `lock`, `ipc`, `mcp`, `relay`). What shipped as
1.0.0 to 1.1.1 splits the code into small part crates, one concern each, with `ccsrv-daemon`, `ccsrv-lock`,
`ccsrv-ipc`, `ccsrv-mcp` and `ccsrv-relay` holding only re-exports. The one-server lock shipped as
`ccsrv-server-lock`, re-exported by `ccsrv-daemon`, not by `ccsrv-lock`. No `service` crate was built.
ccutillib's SPEC §3.5 gives it platform service registration. Ting (snapshot 7917904d25) has its own service
install code and still runs its own copies of the generic server code; no Ting crate depends on `ccsrvlib`.

## Decision

1. A tool depends on six crates: `ccsrv-db` and five facades. Each facade re-exports its part crates and holds no
   code. The spec's crate table lists each facade with its parts.
2. The one-server lock belongs to `ccsrv-daemon`. `ccsrv-lock` holds the lock-file and owner-only parts.
3. Registering and unregistering a tool's server as a platform service is ccutillib's. `ccsrvlib` keeps the
   server's lifecycle. The plain values passed between them, the service names, the port rule and the uninstall
   order are in spec §4.1, agreed with ccutillib.
4. Ting's generic tool registry (`server-core/protocol`) and one-shot client (`cli-botlink`) are inventoried in the
   spec, split into generic and Ting-specific parts, and not lifted until a later milestone decides it.

## Consequences

- Part crates can be added or split without changing what a tool names.
- `ccsrvlib` has no `service` crate. Ting's service code moves to ccutillib when Ting adopts it.
- No Windows service name is set; that waits on a platform decision.
