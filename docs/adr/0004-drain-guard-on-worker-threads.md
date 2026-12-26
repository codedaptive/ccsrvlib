---
version: v0.1
status: accepted
date: 2026-12-26
---

# ADR 0004: A drain guard taken on a worker thread names its connection

## Context

`Drain::enter` ties a guard to its connection through state set on the serving thread. A tool that runs a request
on a worker thread entered a guard tied to no connection, so `Drain::stop` closed that connection as idle while the
request was still running.

## Decision

`Drain::on_this_connection()`, called on the serving thread, returns a clone of the handle bound to that
connection. The tool passes it to the worker and calls `enter()` there. `enter()` keeps its signature: it uses the
bound connection when there is one, else the serving thread's connection, decided in one place.

## Consequences

- Work moved off the serving thread keeps its connection open until its guard drops.
- A tool that moves work without the bound handle still gets the old behaviour; the library cannot detect it. A
  stricter design that makes every guard name its connection would change `ConnectionHandler`, and was not taken.
