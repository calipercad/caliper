# Caliper — Competitive Positioning & Wedge Analysis

> **Status: internal strategy draft, not a plan of record.** This is a brutally
> honest read of whether Caliper is a viable *product*, not validation of one. It
> argues a specific thesis: Caliper is a genuinely impressive engineering artifact
> with a hard product ceiling, one narrow-but-real wedge, and no venture-scale
> business — and the highest-leverage next move is to *validate the wedge cheaply
> before building anything*, especially before building "Caliper Cloud."

---

## 0. The one-sentence read

Caliper competes on OpenSCAD's maker-code-CAD turf without OpenSCAD's 15-year head
start, GUI, or ecosystem; it is mesh-based, so it can never reach the professional
mechanical-CAD tier where the money is; and the AI-plus-Rust-kernel frontier it
looks most modern on is already owned — with funding and a vertically-integrated
machine shop — by Zoo (KittyCAD). What's left is a small, defensible niche that
nobody else serves well: **zero-dependency, auditable, air-gappable, embeddable
pure-Rust CAD.** That niche is real. It is probably not a company.

---

## 1. Competitive teardown

For each competitor: what it is, its kernel, its moat, and specifically where
Caliper *wins* and where it *loses*.

### OpenSCAD — the incumbent Caliper most resembles

- **What it is.** The original "the model is code" CAD. A declarative language
  (`union()`, `difference()`, `hull()`, `minkowski()`), a desktop GUI with a live
  preview pane, ~15 years of use, and the de-facto standard for parametric
  printable parts.
- **Kernel.** *Mesh / CSG*, not B-rep — historically CGAL, now with a fast
  "Manifold" backend. Same fundamental representation class as Caliper. It has no
  real exact fillets either; roundovers are faked with `minkowski`/`hull` and are
  slow.
- **Moat.** Enormous installed base and ecosystem gravity: the Thingiverse /
  Printables **Customizer** reads OpenSCAD files and auto-generates parameter UIs,
  so thousands of remixable parametric designs *are* OpenSCAD files. Libraries
  (BOSL2, MCAD, Round-Anything), 15 years of StackOverflow answers, and a GUI that
  makes the feedback loop visual.
- **Where Caliper wins.** A real expression language with variables and functions
  that feels modern (OpenSCAD's functional-only scoping is famously painful);
  25 engineering-grade parametric skills out of the box; an **AI copilot** OpenSCAD
  has nothing equivalent to; true exact-integer 2D booleans and a 2D constraint
  solver; first-class laser/plotter output (layered cut/score/engrave SVG/DXF/PDF,
  G-code) that OpenSCAD treats as an afterthought; a genuinely nicer terminal UX
  (live TUI, templates, "did you mean?").
- **Where Caliper loses.** No GUI preview — for the maker who wants to *see* the
  knob turn, braille line-art is a novelty, not a substitute. Zero ecosystem: no
  Customizer integration, no BOSL2, no 15 years of answers. OpenSCAD is already
  installed, already taught, already the format Thingiverse speaks. **This is the
  single hardest competitive fact: Caliper is a better-designed tool aimed squarely
  at a solved problem, against an incumbent whose moat is other people's files.**

### CadQuery — the Python B-rep scripter

- **What it is.** A Python, fluent-API parametric CAD library ("code CAD" done in a
  real ecosystem). Popular with engineers who want scripted, version-controlled
  *mechanical* parts.
- **Kernel.** **OpenCASCADE (OCCT)** — a real, industrial B-rep/NURBS kernel. Exact
  fillets, chamfers, shells, lofts on true solids; **exports STEP/IGES**, the
  lingua franca of manufacturing.
- **Moat.** The OCCT kernel (decades of geometry nobody sane reimplements) + the
  entire Python/pip/Jupyter data ecosystem + CQ-editor and jupyter-cadquery for
  preview.
- **Where Caliper wins.** Zero-dependency and single-binary vs. a heavy OCCT/Python
  install; terminal-native and faster to start; AI copilot built in; nicer for pure
  2D/laser work; self-contained and auditable.
- **Where Caliper loses.** **On the kernel, decisively.** CadQuery produces exact
  B-rep solids and STEP files a machinist can load into Fusion. Caliper produces
  tessellated meshes and STL. For mechanical engineering, that is the whole ball
  game. CadQuery is a real tool for real parts; Caliper, for that audience, is a toy
  by representation.

### build123d — CadQuery's modern successor

- **What it is.** A newer, more Pythonic take on code-CAD (builder *and* algebra
  modes), actively winning mindshare from CadQuery in the same audience.
- **Kernel.** Also **OCCT** B-rep. Same STEP/IGES, same exactness.
- **Moat.** Same OCCT + Python ecosystem; momentum as "the better CadQuery"; the
  OCP viewer / VS Code integration.
- **Where Caliper wins / loses.** Identical story to CadQuery: Caliper wins on
  zero-dep/terminal/AI/self-containment, loses hard on kernel and on being outside
  the Python ecosystem where this audience already lives.

### Zoo / KittyCAD (zoo.dev) — the frontier owner, and the real threat

- **What it is.** The best-funded, most direct expression of "AI-native CAD built in
  Rust." They ship: a **Text-to-CAD** engine, **KCL** (a code language that keeps
  *parametric B-rep geometry* connected — "Sketch. Code. Prompt."), **Zoo Design
  Studio** (desktop + in-browser GUI), a geometry-engine **API + MCP** for embedding
  CAD/AI into other apps, DfM + structural/thermal analysis, and — critically — their
  **own CNC machine shop** to manufacture the parts you design.
- **Kernel.** Their **own proprietary CAD kernel written in Rust**, and it is
  **B-rep / parametric**, not mesh. This is the exact high-ground Caliper's
  marketing instinct would reach for ("AI + Rust kernel") — and Zoo got there first,
  with a *real* kernel, real money, and a path all the way to a finished metal part.
- **Moat.** Venture funding (seed + a Series A), a proprietary B-rep Rust kernel
  that took years, an API business, a GUI, and now vertical integration into
  manufacturing. The AI/Rust/CAD narrative is theirs.
- **Where Caliper wins.** Only on the axes Zoo deliberately isn't on:
  fully **local / offline / air-gapped** (Zoo is cloud-centric and its best pieces
  are hosted); **zero-dependency and auditable** (you can read all of Caliper; Zoo's
  kernel is a closed SaaS); **free and self-hostable forever** under Apache-2.0;
  **terminal-native**. These are narrow but genuine.
- **Where Caliper loses.** Kernel (mesh vs. B-rep), funding, the Text-to-CAD quality
  that a B-rep kernel + training investment buys, the GUI, the API-as-a-business, and
  the manufacturing loop. **If the plan were ever "hosted AI text-to-CAD," Zoo is
  precisely the competitor you cannot beat.** Any monetization that points at that
  frontier is pointed at Zoo's guns.

### FreeCAD — the free full-GUI parametric workhorse

- **What it is.** The mature open-source parametric *mechanical* CAD with a full GUI,
  a feature-tree history, workbenches (Part Design, Sketcher, FEM, CAM), and a
  Python API. Hit a real **1.0** recently (topological-naming fixes), which sharply
  raised its credibility.
- **Kernel.** **OCCT** B-rep. Real solids, STEP, a parametric *feature tree* on those
  solids.
- **Moat.** A full free GUI + the OCCT kernel + a huge community + a true parametric
  history tree — the thing hobbyist mechanical engineers actually graduate to.
- **Where Caliper wins.** Scriptable/diffable/headless by nature (FreeCAD's Python is
  bolted onto a GUI-first app); zero-dependency and tiny; AI copilot; laser/craft
  output.
- **Where Caliper loses.** B-rep kernel, parametric feature tree on solids, STEP, a
  GUI, FEM/CAM. For anyone wanting "real CAD for free," FreeCAD is the answer and
  Caliper isn't in the conversation.

### The commercial giants — Fusion 360 / Onshape / SolidWorks

- **What they are.** Professional mechanical CAD. Fusion 360 (Autodesk, cloud-ish,
  cheap/free-for-hobbyists), **Onshape** (PTC, fully cloud, with real version control
  and branching — the "CAD in the browser with git-like history" product), SolidWorks
  (Dassault, the industry desktop standard).
- **Kernel.** Industrial B-rep (Parasolid / ASM) + NURBS, feature trees, assemblies,
  drawings, simulation, PDM.
- **Moat.** Decades of kernel work, file-format lock-in (`.sldprt`, STEP),
  professional workflows, education pipelines, and ecosystems of plugins and trained
  users.
- **Where Caliper stands.** It does not compete and should never claim to. The one
  idea worth *stealing* from this tier is Onshape's insight that **versioning and
  reproducibility are a feature** — which is the half of Caliper's story (text,
  diffable, git-native) that is actually differentiated. The rest (B-rep, assemblies,
  simulation, drawings) is a ceiling Caliper's representation can't reach.

### Teardown summary

| Competitor | Kernel | Caliper wins on | Caliper loses on |
|---|---|---|---|
| OpenSCAD | Mesh/CSG | Language, AI, skills, laser output, UX | GUI, 15-yr ecosystem, Customizer/Thingiverse |
| CadQuery | OCCT B-rep | Zero-dep, terminal, AI, self-contained | **Kernel (B-rep/STEP)**, Python ecosystem |
| build123d | OCCT B-rep | Zero-dep, terminal, AI, self-contained | **Kernel (B-rep/STEP)**, Python ecosystem |
| Zoo/KittyCAD | **Own Rust B-rep** | Offline/air-gap, auditable, free, local | **Kernel, funding, GUI, API biz, manufacturing** |
| FreeCAD | OCCT B-rep | Scriptable/diffable, zero-dep, AI | Kernel, feature tree, STEP, GUI, FEM/CAM |
| Fusion/Onshape/SolidWorks | Industrial B-rep | (doesn't compete) | Everything professional-mechanical |

The pattern is stark: against the *mesh* world (OpenSCAD) Caliper loses on
**ecosystem**; against the *B-rep* world (everyone else) Caliper loses on **kernel**.
Its wins are always the same four words — zero-dependency, terminal, auditable, AI —
and those four words only matter to a specific, narrow buyer.

---

## 2. Structural weaknesses — be ruthless

### 2.1 Mesh, not B-rep — a ceiling, not a to-do item

Caliper represents all 3D as triangle meshes (`Mesh`), with precision "a function of
segment count." That is a deliberate, coherent design — and it is also a hard cap on
what Caliper can ever be:

- **No exact fillets or NURBS.** A filleted edge is a faceted approximation
  (`fillet … seg=N`), not an exact arc. A "round" is a polygon. Crank `seg` up and
  you trade file size and triangulation fragility for a smoother lie.
- **Tessellation artifacts are structural.** Every curved surface is already
  tessellated at creation; booleans and CSG then operate on that soup. There is no
  underlying exact surface to fall back to. "Watertight at this `seg`" is the best
  guarantee available.
- **No parametric feature tree on solids.** Caliper replays a *command history* (great
  for diffability), but there is no editable feature tree on a solid — no "select that
  fillet, change its radius, everything downstream updates." That's the core
  interaction of professional mechanical CAD, and mesh representation can't offer it.
- **No STEP / IGES export — the quiet dealbreaker.** Caliper exports STL/OBJ (mesh)
  and 2D vector formats. It *cannot* emit STEP or IGES, because it has no B-rep to
  export. STEP is the handoff format for manufacturing and for every other CAD tool.
  **A mesh-only CAD tool is permanently outside the professional interchange graph.**
  For 3D-printing and laser that's fine (STL/SVG are the targets). For mechanical
  engineering it is disqualifying, full stop.

**Consequence:** the entire "professional mechanical CAD" market — the one with
budgets — is unreachable by representation, not by missing features. No roadmap of
"more skills" or "more fillet generality" changes this. Be honest in every piece of
positioning: Caliper is a *maker / laser / 3D-print / parametric-generation* tool, and
calling it anything adjacent to SolidWorks invites an instant, fatal comparison.

### 2.2 The std-only / zero-crate constraint — philosophically pure, operationally costly

The zero-third-party-crate rule is the project's identity and its best story (see
§3.2). It is also actively working against the single thing that matters most in a
geometry kernel: **robustness.**

- CAD's hardest problem is numerically robust booleans and triangulation. Mature
  kernels lean on decades of hardened code (CGAL's exact predicates, OCCT, Manifold).
  Caliper reimplements all of it in-tree — admirably, but it is reinventing the most
  bug-prone code in the field with one maintainer and no external battle-testing.
- The evidence is in the repo's own history. A **headline involute gear shipped
  non-manifold** (a ±π angle-wraparound self-touched a tooth across the branch cut)
  and stood for roughly a month until a manifold guard caught it (v1.16 / Phase 27).
  The hardening pass also found an ear-clipper stall that "tore the cap," a
  `revolve` that left axis poles unwelded, and an offset that returned
  self-intersecting junk. These are exactly the classes of bug that a dependency on a
  hardened kernel would never have produced.
- The honest framing: *a guard that turns "silently wrong solid" into "clean error"
  is good engineering — but needing that guard, repeatedly, on primitives as basic as
  a gear and a lathe revolve, is the direct cost of refusing a robust kernel.* The
  rule that makes Caliper auditable (§3.2) is the same rule that makes its geometry
  fragile. You cannot sell "auditable and zero-dep" without also owning "and therefore
  I carry the robustness risk a crate would have absorbed."

### 2.3 Distribution and ecosystem — effectively zero

- Deliberately **not on crates.io** ("the kernel API is still moving"), so the
  "embeddable pure-Rust kernel" pitch (§3.3) is blocked at the front door: you embed
  it by git dependency against a moving API, which no serious adopter wants.
- No GUI, so the maker who thinks visually is not a customer.
- No Customizer/Thingiverse/BOSL2 gravity, no Python ecosystem, no community.
- One maintainer, 237 tests, CI green — excellent craft, but a bus factor of one on
  the hardest code in the field.

### 2.4 The frontier is taken

Zoo owns "AI + Rust + CAD" with a real B-rep kernel, funding, a GUI, an API business,
and a machine shop. Caliper's most modern-sounding angle is Zoo's home turf. Any
strategy that marches toward hosted AI CAD marches into Zoo.

---

## 3. Wedge users — who OpenSCAD *and* Zoo both underserve

A wedge has to be a segment that (a) OpenSCAD underserves, (b) Zoo underserves, and
(c) Caliper's *specific* strengths uniquely fit. Three candidates, ranked by how
defensible they actually are.

### 3.1 Air-gapped / auditable / reproducible-build contexts — **the strongest wedge**

- **Who.** Defense/aerospace suppliers, regulated hardware (medical-device,
  nuclear, industrial safety), security-conscious shops with no-network build
  environments, and the reproducible-build / supply-chain-security crowd (Nix, SLSA,
  "we audit every dependency"). People for whom "it phones home" or "it pulls 400
  transitive crates" is a compliance problem, not a preference.
- **Why they'd switch.** Zoo is cloud — *disqualified* for air-gapped work before the
  conversation starts. OpenSCAD is local but drags CGAL/Qt/boost and a GUI stack
  through your audit. Caliper is a **single std-only binary you can read end to end**,
  runs fully offline, deterministic, and version-controllable as plain text. For this
  buyer, Caliper's two "weaknesses" (zero-dep, no cloud) are the entire value
  proposition.
- **What's missing today.** A reproducible/pinned release story (the sha256-pinned
  tap is a good start; extend to signed, verifiable, offline-installable artifacts and
  an SBOM-that-says-"nothing"); an explicit "runs with zero network, here's how to
  prove it" doc; and clarity that mesh output (STL/DXF/G-code) is sufficient for the
  target workflows (it is, for fixtures/brackets/panels/3D-print — *not* for
  STEP-based mechanical handoff, which this buyer may still need elsewhere).
- **Validate cheaply, without building.** (1) 8–10 interviews via defense/hardware
  and reproducible-build communities (NixOS Discourse, r/hardware, relevant Slacks):
  "when a tool needs network or an unauditable dependency, what happens to it in your
  environment?" (2) A landing page — "Auditable, air-gapped, zero-dependency CAD" —
  with an email capture and a "request the hardened build" button; measure intent.
  (3) Post the auditability angle to Hacker News / r/rust and read whether *this*
  framing (not the maker framing) is what resonates.

### 3.2 Pure-Rust embeddable kernel — real, but gated

- **Who.** Rust developers building services/apps that need to *generate* geometry
  from parameters: config-to-part pipelines, procedural/generative tools, internal
  "parts-on-demand" services, simulation/game tooling. People who would embed a CAD
  kernel if it didn't mean adopting OCCT's C++ build or a cloud API.
- **Why they'd switch.** The others embed *precisely badly*: OCCT is a C++ build
  nightmare with a huge surface; Zoo's engine is a hosted API (network + vendor
  dependency + cost per call). `cad-core` is a `std`-only crate — add one line, call
  it in-process, no network, no C++, no dep tree. For an embedder, "zero dependencies"
  is a feature you can feel.
- **What's missing today.** It is **not on crates.io**, and the API is explicitly
  "still moving." That blocks the wedge entirely — nobody builds on a git dependency to
  an unstable API. Also missing: a stable, documented library API (vs. the CLI), and
  the honest caveat that you get *mesh* output, so this fits generative/visual/printable
  use, not exact mechanical.
- **Validate cheaply.** (1) Publish a *read-only probe*: a "use cad-core as a library"
  doc + one worked embedding example, and watch for git-dependency adoption and issues.
  (2) Ask directly in r/rust / This Week in Rust: "would you use a std-only CAD kernel
  crate? what would you build?" (3) Only if signal is real, commit to crates.io + API
  stability — that commitment is the actual product here, so don't make it before the
  demand is shown.

### 3.3 Terminal-native / git-diffable / CI-reproducible engineering — **real but thinner than it looks**

- **Who.** Engineers who want designs as code in the repo: PR-reviewed parts,
  CI-generated STLs/DXFs, reproducible artifacts, "the part is a `.cad` file next to
  the firmware."
- **Why they'd (maybe) switch.** Caliper is text-first, diffable, headless, and has an
  AI copilot — a nicer language and workflow than OpenSCAD's.
- **The honest problem.** OpenSCAD *already does headless CI* (`openscad -o part.stl
  part.scad`) and is already diffable text. So the differentiation here is only DX +
  AI copilot + a better language — a *preference* delta, not a *capability* delta. That
  is a weak wedge: you're asking people to leave a 15-year incumbent for a nicer syntax.
  Treat this as the **adoption/marketing story** (where it's genuinely attractive), not
  as a defensible business wedge. The AI copilot is the only part here Zoo/OpenSCAD
  can't trivially match offline — lead with that if you lead with this at all.
- **Validate cheaply.** Fold into §3.1's HN/r/rust probe; measure whether "AI copilot
  for code-CAD, in your terminal, offline" pulls more than "better OpenSCAD."

**Wedge verdict:** §3.1 (air-gapped/auditable) is the only wedge where Caliper's
strengths are *disqualifying advantages* for competitors rather than mere preferences.
§3.2 is real but gated by the crates.io/API-stability decision. §3.3 is a marketing
angle, not a moat. Spend validation effort on §3.1 first.

---

## 4. Monetization reality-check

### The proposed model: open-core + hosted "Caliper Cloud"

**Honest verdict: the "Caliper Cloud" half is the weakest option on the table, and
should probably not be built.** Three problems:

1. **The product is defined by being local.** Terminal-native, offline, air-gappable
   is the *whole* identity. A hosted cloud tier fights the core value proposition — and
   it specifically alienates the §3.1 wedge (air-gapped buyers) that is Caliper's best
   shot.
2. **What would Cloud even sell?** Hosted rendering (the terminal does that)? Storage
   (it's a git file)? That leaves **hosted AI text-to-CAD** as the only real "Cloud"
   product — which is **exactly Zoo's business**, where Zoo has a B-rep kernel, funding,
   and a head start. You would be spinning up undifferentiated SaaS to lose to a
   better-capitalized incumbent on their own turf.
3. **Mesh output caps willingness-to-pay.** The buyers who pay real money for CAD want
   STEP and exact solids. Caliper can't give them that, so the paying tier is thin by
   representation.

### What would someone concretely pay for, and how much?

Ranked by realism:

1. **Commercial / embedded kernel license (dual-licensing).** The §3.1/§3.2 buyer who
   wants to embed `cad-core` in a *proprietary* product or ship it in a device, and
   needs a license other than "whatever the open core is," plus an indemnity/support
   SLA. This is the most honest fit — it monetizes the genuine wedge. **But the market
   is small** (tens, maybe low hundreds of such shops), deals are bespoke, and it
   depends on the licensing decision in §5. Pricing: per-seat or per-product annual
   license in the low-thousands to low-tens-of-thousands; not a scalable SaaS curve.
2. **Support / consulting for regulated & air-gapped adopters.** "We need it to do X,
   hardened, with an audit trail, on our offline network." Dependable, immediate,
   services-margin revenue — and it doubles as §3.1 customer discovery. Not venture
   scale; a lifestyle/consultancy business. Pricing: standard consulting day rates.
3. **A hosted text-to-CAD API.** Listed only to dismiss it: this is Zoo's game with a
   weaker kernel. Don't.
4. **"This is an open-source project, not a business."** The most intellectually
   honest option. Caliper is a superb portfolio artifact and a legitimate OSS tool.
   Run it as OSS, let it build reputation and the §3.1/§3.2 niche organically, and
   monetize *only* via (2) support when inbound demand appears. Zero sunk cost chasing
   a market that isn't there.

### Recommendation

**Do not build Caliper Cloud.** Pursue, in order: (a) treat Caliper as an open-source
project + portfolio artifact that is *already* delivering its main return (credibility,
craft, a real tool); (b) stand up lightweight **support/consulting** as the only paid
motion, triggered by inbound from the §3.1 niche; (c) keep a **dual-license / embedded
commercial license** in your back pocket for §3.2, but only arm it *after* §3 validation
shows real embedders — and after fixing the license-gives-away-the-kernel problem in §5.
There is a *small lifestyle/consultancy business* possible here. There is **no
venture-scale business** here, and pretending otherwise burns effort on a Cloud product
that fights the product's own identity and runs straight at Zoo.

---

## 5. P0 legal checklist — gates all paid work

These are the concrete blockers before any dollar changes hands. The repo already has
`CLA.md`, `CONTRIBUTING.md` (CLA + DCO), `LICENSING.md`, and an Apache-2.0 core — good
scaffolding, but with two real problems to resolve. *(Not legal advice; a lawyer must
review before any commercial launch — the repo itself says so.)*

1. **CLA — confirm it actually enables relicensing.**
   - Verify `CLA.md` grants the project owner a license broad enough to *relicense/dual-
     license* contributions (an Apache-style ICLA/CCLA or Harmony-style grant), not just
     a DCO sign-off. A DCO alone does **not** let you dual-license others' contributions.
   - Add a **CLA-assistant bot** so every PR is covered automatically; backfill signatures
     from existing contributors (currently likely just the maintainer — easy now, hard later).
   - **Action:** audit the grant language against a known template; wire up the bot; keep a
     signed-CLA ledger.

2. **License choice — resolve the "Apache-2.0 gives away the kernel" tension. (Most important.)**
   - The monetizable asset (§4) is the **embeddable kernel**. **Apache-2.0 lets anyone embed
     it in a closed product for free** — which directly undercuts any embedded/commercial
     license you'd try to sell. The classic open-core lever is a **copyleft core (AGPL/GPL)
     + a paid commercial exception**: free for open use, pay to embed in proprietary/closed
     products. Apache-2.0 forecloses that lever.
   - **Decision required, eyes open:** keep Apache-2.0 (maximize adoption/trust, forgo kernel
     licensing revenue — consistent with the §4 "OSS + support" recommendation), **or** move
     the core to AGPL-with-commercial-exception (preserve the dual-license business, at some
     adoption/goodwill cost). You cannot have both. Given §4, Apache-2.0 + support is the
     coherent choice — but make it *deliberately*, and know you're giving up the kernel-license
     line of business when you do. The CLA must support whichever you pick (and must be in place
     *before* any relicensing is even possible).
   - **Action:** pick the model explicitly, document the rationale in `LICENSING.md`, and have
     a lawyer confirm the CLA grant matches it.

3. **Trademark — "Caliper" is high-risk; search before investing in the brand.**
   - "Caliper" is a generic measuring-tool word and a **crowded mark**: the IMS **Caliper**
     analytics standard, **Caliper** Corporation (transportation software), the **Caliper**
     e-book library, and others already use it in software/tech. A registrable, enforceable
     wordmark on "Caliper" alone for CAD software is doubtful and possibly already conflicted.
   - `calipercad` / `calipercad.github.io` / the org name is far more defensible — lead the
     brand there.
   - **Action, in order:** (1) a knockout trademark search (USPTO TESS + common-law) on
     "Caliper" in the software class **before** any paid-brand investment; (2) if conflicted,
     consolidate on "CaliperCAD" as the protectable mark; (3) secure the domains/handles/org
     names consistently; (4) only then consider a registration. **Do this first — a rebrand
     after you've built goodwill is the expensive outcome.**

---

## 6. Bottom line

There is a *small, real* business here and **no venture-scale one.** Caliper is an
exceptional engineering artifact competing in the wrong shape: it is out-ecosystem'd by
OpenSCAD in the mesh/maker world and out-kerneled by CadQuery, build123d, FreeCAD, and
(with funding, a GUI, and a machine shop) Zoo in the B-rep world — and its mesh
representation permanently bars it from the professional-mechanical tier where budgets
live. Its genuine, defensible wedge is narrow but unique: **zero-dependency, auditable,
air-gappable, embeddable pure-Rust CAD** for regulated/defense/reproducible-build and
Rust-embedder contexts that OpenSCAD *and* Zoo both structurally fail to serve. The
single highest-leverage next move is therefore **not** to build Caliper Cloud and **not**
to add more geometry features — it is to **spend two weeks and near-zero dollars
validating the air-gapped/auditable wedge (§3.1): a focused landing page, 8–10 interviews,
and one HN/r/rust probe that tests the *auditability* framing rather than the maker
framing.** If that wedge shows real pull, arm the dual-license/support motion (after
settling §5's license tension). If it doesn't, the honest and still-valuable outcome is:
Caliper is a first-class open-source project and portfolio piece — run it as one, and let
support revenue find you rather than the reverse.
