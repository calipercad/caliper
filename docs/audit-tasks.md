# Pre-launch audit tasks (2026-12-25)

Remaining items from the 2026-12-25 deep audit, written so a human or agent
contributor can pick one up without the audit report. Each task lists
acceptance criteria; a task is done when its criteria are demonstrably met
(test, CI run, or screenshot/link in the PR), not when code merely exists.

Already fixed in the audit-fix PR: skill bore/root parameter validation
(silent wrong-part export), README import-claim softening, AI-mode
filesystem-command block.

## 1. README demo GIF + playground prominence

The browser playground is the best zero-install conversion asset and is
currently buried in the Status section; the README has no visual proof.

- [ ] 30–45 s GIF/video above Install showing: gear skill → render,
      laser-box example → SVG, TUI orbit.
- [ ] "Try in browser" playground link in the README hero (first screen),
      not only in Status.
- [ ] Acceptance: GIF renders on github.com repo page; playground link
      opens the live WASM demo; no README claim in the hero exceeds what
      the demo shows.

## 2. Prebuilt release binaries + stated MSRV

Install is currently brew-tap-with-trust-step or `cargo install --git`;
the maker audience (3D printing / laser) is mostly non-Rust.
`rust-version = "1.100"` is unstated in the README.

- [ ] Release workflow building macOS arm64/x64 + Linux x64 binaries,
      attached to GitHub Releases with checksums.
- [ ] README Install leads with binary download; source routes remain.
- [ ] README states the MSRV number explicitly (or MSRV is lowered and
      CI proves the lower floor).
- [ ] Acceptance: a clean machine without Rust can download, run
      `cad tutorial`, and export an STL from `examples/print-gear.cad`.

## 3. Verify AI default model live

Default model string in `crates/cad-core/src/ai/mod.rs` must be checked
against the live API before launch; a wrong string makes every first
`ai` run error.

- [ ] One real `cad ai "..."` run with a real key succeeds end to end.
- [ ] Acceptance: transcript recorded in PR/issue (key redacted);
      model string corrected if needed.

## 4. Broaden import parsers (or keep the softened claim)

Import currently targets the SVG/DXF/STL subset Caliper itself writes
(`crates/cad-core/src/import/mod.rs`). The README now says so.

- [ ] Either: import round-trips sample files exported from Inkscape
      (SVG), Fusion/LibreCAD (DXF), and a slicer (STL), with fixture
      tests per source; or the softened README wording stays.
- [ ] Acceptance: fixture files in repo + tests asserting imported
      geometry bbox/entity counts; failures produce clean errors, never
      silently mangled geometry.

## 5. Parameter-validation sweep, remaining skills

Bore/root validation landed for gear/flange/sprocket/pulley/cam. Sweep
the rest (knob bore is clamped silently, enclosure/gridfinity/boxjoint
dimensions, living_hinge, dovetail, etc.).

- [ ] Every skill errors cleanly on parameters that would invert,
      self-intersect, or silently clamp geometry — no silent wrong part.
- [ ] Acceptance: absurd-input test per skill (like
      `crates/cad-core/tests/audit_fixes.rs`), all green.

## 6. Discoverability

- [ ] GitHub topics set (cad, parametric, rust, 3d-printing, laser-cutting,
      cnc, terminal, wasm).
- [ ] Social preview image uploaded.
- [ ] Caliper added to punitmishra.com selected work.
- [ ] SKILLS.md gallery thumbnails (rendered previews per skill).
- [ ] Acceptance: repo page shows topics/preview; site links the repo
      and playground.

## 7. Contributor friction: CLA + DCO

Both a CLA and DCO sign-off are currently required, with zero external
contributors yet. The CLA exists for open-core relicensing (LICENSING.md).

- [ ] Decide: keep both with a one-paragraph public rationale in
      CONTRIBUTING.md, or drop to DCO-only until a commercial edition
      is real.
- [ ] Seed 5 good-first-issues (from tasks 1/5/6 above where suitable).
- [ ] Acceptance: CONTRIBUTING.md states the decision and rationale;
      5 labeled issues exist.

## 8. Slicer/laser-app verification of exports

Audit verified STL/SVG/DXF structure and dimensions programmatically;
outputs have not been opened in real slicer/laser software.

- [ ] print-gear STL sliced (e.g. PrusaSlicer/Bambu Studio) with no
      repair warnings; laser-box SVG/DXF opened in LightBurn/Inkscape
      with correct mm scale and layer roles.
- [ ] Acceptance: screenshots or recorded results linked from the
      launch checklist; any scale/role bug filed with a fixture.
