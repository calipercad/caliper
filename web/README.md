# Caliper browser playground

A "try Caliper in your browser, no install" page. It compiles the std-only
Caliper kernel (`cad-core`) to WebAssembly via the `cad-wasm` crate, then runs
`.cad` scripts entirely client-side — type a script, hit **Run**, and see a
crisp **SVG** render (for 2D designs) or the braille/ASCII terminal preview
(for 3D designs).

Nothing is sent to a server: the kernel runs in your tab.

```
web/
├── index.html     the editor + preview UI (self-contained, inline CSS)
├── app.js         loads caliper.wasm and drives its C ABI (no wasm-bindgen)
├── caliper.wasm   the compiled kernel  ← regenerate with build.sh
├── build.sh       build + copy the wasm here
└── README.md      this file
```

## Build the WebAssembly module

One-time: add the target.

```bash
rustup target add wasm32-unknown-unknown
```

Then build the `cad-wasm` crate and copy the artifact into `web/`:

```bash
./web/build.sh
```

That runs, from the repo root:

```bash
cargo build -p cad-wasm --target wasm32-unknown-unknown --release
cp target/wasm32-unknown-unknown/release/cad_wasm.wasm web/caliper.wasm
```

No `wasm-pack` and no `wasm-bindgen` are needed — `cad-wasm` exposes a small
hand-written `extern "C"` ABI (`cad_alloc` / `cad_run` / `cad_free`), so the raw
`.wasm` loads directly with `WebAssembly.instantiateStreaming`. The committed
`caliper.wasm` is just the output of the command above; rebuild it whenever the
kernel changes.

The module is ~820 KB. If you have [`wasm-opt`](https://github.com/WebAssembly/binaryen)
installed, `build.sh` will shrink it automatically (optional).

## Serve it locally

`file://` will not work (browsers block `fetch` of the wasm and cross-origin
module loads). Serve the folder over HTTP:

```bash
python3 -m http.server -d web 8000
```

Then open <http://localhost:8000>. Any static file server works (`npx serve web`,
`caddy file-server`, …).

## Deploy to GitHub Pages

The folder is plain static files with relative paths, so it is Pages-ready:

- Point Pages at this `web/` directory (e.g. a workflow that uploads `web/` as
  the Pages artifact, or set Pages "source" to a branch/folder containing it).
- Ensure the host serves `.wasm` with `Content-Type: application/wasm` (GitHub
  Pages already does). `app.js` also falls back to a plain `ArrayBuffer`
  instantiate if streaming is rejected, so a wrong MIME type still works.

> Deploying is intentionally left to the maintainer — this directory ships the
> page and the build recipe, not a Pages workflow.

## How it fits together

```
.cad script ──▶ cad_alloc + cad_run ──▶ cad-core Interpreter.exec_script
                                             │
                        2D shapes? ──yes──▶ export::svg  ──▶  SVG   (tag 'S')
                                             │
                        else (3D/empty) ───▶ render ascii ──▶ text  (tag 'T')
                                             │
                        interpreter error ─▶ message      ──▶ error (tag 'E')
```

See [`crates/cad-wasm/src/lib.rs`](../crates/cad-wasm/src/lib.rs) for the ABI
contract and [`app.js`](app.js) for the ~30 lines of JS that marshal it.
