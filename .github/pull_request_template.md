<!-- Thanks for contributing to Caliper! Keep this short. -->

## What & why

<!-- One or two sentences: what does this change, and why? Link any issue. -->

## Checklist

- [ ] `cargo +stable test --workspace` passes
- [ ] `cargo +stable fmt --all --check` is clean
- [ ] `cargo +stable clippy --all-targets --all-features -- -D warnings` is clean
- [ ] **No new third-party crate** in `cad-core` or `cad-cli` (the kernel and CLI
      are `std`-only, zero-dependency — this is a hard line; new crates are only
      ever acceptable in a separate "edge" crate, and even then rarely)
- [ ] Tests added/updated for the change (every fix gets a test)
- [ ] Commits are signed off (`git commit -s`) per the [CLA](../CLA.md) + DCO

## Notes for reviewers

<!-- Anything that needs a closer look, trade-offs, follow-ups. -->
