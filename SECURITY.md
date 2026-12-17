# Security Policy

The Code Chi server library runs a tool's server process, its local socket, its MCP endpoint and its database on the
user's own machine. A tool trusts it to serve only the user who started it, to refuse a peer it cannot talk to, and
to open the tool's database the same safe way every time. If you find a way to break that trust, please report it
privately.

## Reporting a vulnerability

**Do not open a public issue.** Report it privately, either way:

- through GitHub's private vulnerability reporting:
  <https://github.com/codedaptive/ccsrvlib/security/advisories/new>;
- by email to <security@codedaptive.com>.

Please include:

- the part affected (the crate),
- the tag or commit,
- steps to reproduce.

Do not include secrets in a report or an issue.

## What to expect

- **Within 3 working days:** we acknowledge the report.
- **Within 10 working days:** we tell you whether we confirm it and how serious we judge it.
- **Within 90 days of the report:** we publish the fix in a new tag. The changelog entry for that tag says what was
  fixed, and a GitHub security advisory names the affected versions and credits you unless you ask us not to.

We work the problem privately until the fix is published. If a fix needs longer than 90 days, we agree a new date
with you before the 90 days run out. Please keep the report private until the fix is published or that date passes.

## Supported versions

Fixes go into the newest tag only.
