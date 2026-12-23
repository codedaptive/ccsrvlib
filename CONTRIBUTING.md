# Contributing to the Code Chi server library

Thank you for your interest in ccsrvlib. This document explains how to contribute.

The short version: **contributions are open.** Open an issue to report a problem or propose something the library
should hold, or open a pull request to contribute code.

---

## Issues: tell us what you know

If you have found a bug, seen the library behave differently on your platform, or need a piece of server
infrastructure it does not hold yet, **open an issue and tell us.** You do not need a fix in hand.

Good issues include what you observed or are proposing, why it matters, the crate and tag, and your
operating system.

How the code moves is worth knowing when you file: development happens in a private tree and lands here as each
change is validated. This repository is downstream of that work.

---

## Pull requests

Pull requests are open and welcome. Before a large change, open an issue first to check the direction: a large patch
can collide with a change already in flight, and accepted patches may be ported to the private tree before the next
release.

The library has a narrow job: infrastructure only. A change that puts one tool's logic in it (an index, a test
selection, a rule) will not be accepted; that belongs in the tool.

Keep changes focused and describe what the change does and why. Before you send one, run both of these and make sure
they pass:

```bash
make test GROUP=all
make clippy
```

The Make targets run Cargo offline, without Jin. `make test` defaults to `GROUP=unit`; use
`GROUP=integration` for integration tests or `GROUP=all` for all test targets. To select a crate, use
`make test-one DIR=crates/<crate> CLASS=unit`, with `CLASS=integration` or `CLASS=all` as alternatives;
`DIR=.` selects the workspace. `CLASS` defaults to `unit`. Both test targets fail if no test passes.

House rules for the code:

- One function per source file, under 150 lines.
- Each crate's tests live in that crate's `tests/` folder and test that crate's promises only.
- Comments say what the code does now. Keep them true when you change the code.

Your contribution is released under the MIT License in `LICENSE`.

---

## Reporting security issues

**Do not report security-sensitive issues in public.** See [`SECURITY.md`](SECURITY.md) for how to report one
privately.

---

## A note on conduct

Engage in good faith, assume good faith in others, and keep discussion focused on the work. That covers it.
