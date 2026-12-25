# Security Policy

## Reporting a vulnerability

**Please do not open a public issue for security problems.** Report them
privately through GitHub's **"Report a vulnerability"** button on the
[Security tab](https://github.com/calipercad/caliper/security/advisories/new) of
this repository (GitHub private vulnerability reporting). That opens a private
advisory only the maintainers can see.

Include, where you can: the version (`cad version`), your OS, a minimal `.cad`
script or input file that triggers it, and what you expected vs. what happened.

This is a small open-source project maintained on a best-effort basis — expect an
acknowledgement within a few days and a fix timeline once the report is triaged.
Please give us a reasonable window to ship a fix before any public disclosure.

## Supported versions

Only the **latest released version** is supported with security fixes. Upgrade
before reporting if you can.

## Where the risk actually is

Caliper's design keeps the attack surface deliberately small, which also tells
you where to look:

- **The kernel (`cad-core`) and CLI (`cad-cli`) have zero third-party crate
  dependencies** — there is no transitive supply chain to audit, and the whole
  thing builds offline. This is a feature; please help keep it true.
- **External programs only at the edges:** `curl` for the AI bridge, `stty` for
  the TUI's raw mode. No other process is spawned.
- **The AI bridge handles your `ANTHROPIC_API_KEY`.** It is written to a private
  `0600` file and passed to `curl` via `--config` (never on the command line /
  `ps`). The request body is the only thing sent over the network, and only when
  you run `ai`. Everything else runs fully offline.
- **Importers parse untrusted input** — SVG, DXF, STL, and TrueType font files.
  Parser robustness against malformed/malicious input (DoS, panics, OOM) is
  in scope; please report crashes or unbounded memory on crafted inputs.

Out of scope: anything requiring a modified build, and the behavior of the
Anthropic API itself (report API issues to Anthropic).
