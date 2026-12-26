---
version: v0.1
status: accepted
date: 2026-12-26
---

# ADR 0003: Drain-first shutdown and upgrade

## Context

Spec §4 promised that an upgrade lets the running server finish its in-flight requests, but named no mechanism.
`ccsrv-host` hands whole connections to `ConnectionHandler::serve` and never sees a request boundary, and a
long-lived relay keeps one session open for hours, so counting sessions would never drain. The library must not
parse a tool's protocol. A tool that ignores cancellation, or a client that stops reading, must not block an upgrade
for ever. On Windows a close could drop a reply the client had not yet read.

## Decision

1. **One drain part crate.** `ccsrv-drain` holds `Drain`, `DrainGuard`, `DrainEnd` and `CloseReason`. The socket host
   and the HTTP server both use it, so it sits below both (house design rule 1); `ccsrv-host`, `ccsrv-http-server`
   and `ccsrv-daemon` re-export it.
2. **One handle per server.** The socket and HTTP sides share clones of one `Drain`, so a single
   `stop(drain_limit, cancel_grace)` drains both with the same limits.
3. **The tool owns every duration.** `ccsrvlib` sets no default and hides no multiplier. `drain_limit +
   cancel_grace` bounds the two waits for counted requests, not the total time to exit: `Drain::stop` runs the
   connection closers synchronously, so their work adds to it. The socket host's `Cut` closer closes within a window
   of `cancel_grace`, normally on a separate thread. `HostDaemon::stop(close_wait)` then adds up to `close_wait` for
   the peer-read wait on Windows (clients close in parallel; Unix does not wait). `HttpListener::stop` is the tool's
   to sequence (point 8).
4. **Requests are counted, not sessions.** The tool takes a guard per request; the HTTP server does so itself. An
   idle connection closes when the drain starts, or when its last guard drops; accept loops stop at drain start.
5. **Three phases.** Wait up to `drain_limit` for counted requests; then set cancellation, call closers with `Limit`
   and wait up to `cancel_grace`; then close what remains with `Cut`. Closing does not stop a tool handler; the
   server exits anyway, so an upgrade always completes.
6. **HTTP answers for the tool.** Requests admitted during a drain get 503 with `Retry-After`; at the limit a
   separate closer lets a reply already being written finish within the cancel grace, then cuts.
7. **Socket clients get a bounded close.** `HostDaemon::stop(close_wait)` and `close_clients(close_wait)` take a
   tool-supplied wait: shut the write side, wait for the peer to read (on Windows `FlushFileBuffers` on a helper
   thread, bounded by the deadline; on Unix no wait), then shut both sides. The wait is best effort.
8. **Order at stop.** The tool calls `HttpListener::stop` as soon as `Drain::stop` returns, and the listener stop shuts
   its sockets rather than waiting on writers, so a refusal blocked on a client that never reads fails at once.
9. **"Restarts" means drain, exit, next start.** After the drain the server exits; the service manager, or
   `reach_server` on the next call, starts the new binary. The one-server lock keeps old and new from both serving.

## Consequences

- A tool chooses how long upgrades may wait. Requests are waited on for at most `drain_limit + cancel_grace`. The
  socket `Cut` closer runs detached, so its `cancel_grace` window bounds when those connections finish closing, not
  when the server exits; the time to exit includes the synchronous closers and, on Windows, `close_wait`, both set
  by the tool.
- Socket tools must take a guard per request, or their requests are not protected by the drain.
- A client may still miss a reply cut at the end of the cancel grace; that is the price of a bounded upgrade.
