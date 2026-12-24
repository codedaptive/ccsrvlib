---
version: v0.1
status: accepted
date: 2026-12-23
---

# ADR 0002: Tests run through Make, with Jin off

## Context

At the start of milestone 1 the repository had no `make test`, and the team's tests must run through Make with Jin
disabled. A test command that reports success when no test ran would let an empty or broken suite pass.

## Decision

`make test` and `make test-one` are the test commands, as spec §7 states them. A run that passes no test fails. The
only run that may report no tests is `make test-one` on the current zone's own `rust` folder when that folder does not
exist. A path that names nothing testable exits 2.

## Consequences

- An empty suite or a wrong path never reads as a pass.
- When Jin is turned on, spec §7 and this ADR are revised together.
