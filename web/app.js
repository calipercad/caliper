// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Caliper CAD
//
// The browser side of the Caliper playground. It loads caliper.wasm (the
// cad-wasm crate, compiled to wasm32) and drives its hand-written C ABI:
//
//   cad_alloc(len)      -> ptr   allocate `len` bytes in wasm memory
//   cad_run(ptr, len)   -> ptr   run the script; returns [u32 len][kind][body]
//   cad_free(ptr, len)  -> ()    release a buffer
//
// The result payload's first byte is a kind tag: 'S' = SVG, 'T' = ASCII/text,
// 'E' = error. No wasm-bindgen, no bundler — just fetch + instantiate.

const KIND = { SVG: 0x53, TEXT: 0x54, ERROR: 0x45 }; // 'S' 'T' 'E'

const EXAMPLES = {
  gear:
`# A 24-tooth involute spur gear with an 8 mm bore.
# No 'thickness' -> a flat 2D profile, exported as crisp SVG.
units mm

skill gear teeth=24 module=3 bore=8 name=gear

render mode=2d`,

  "laser box":
`# A finger-jointed box, unfolded flat for a laser cutter.
# Every panel interlocks via castellated edges.
units mm

skill boxjoint width=80 depth=60 height=40 thickness=3 finger=8 lid=true name=case

render mode=2d`,

  honeycomb:
`# A ventilated hex-grid panel — speaker grille, vent, or decor.
# 120 x 80 mm plate, 10 mm cells, 2 mm walls, 6 mm solid margin.
units mm

skill honeycomb width=120 height=80 cell=10 wall=2 margin=6 name=grille

render mode=2d`,

  "3D box":
`# A bored block in 3D. With no 2D shapes to vectorise, the kernel
# falls back to its braille/ASCII preview, shown here as text.
units mm

box 40 40 20 name=blk
cylinder 8 30 name=bore
translate 20 20 -5 target=bore
subtract blk bore name=part

render mode=hlr view=iso`,
};

let wasm = null;

const $ = (id) => document.getElementById(id);
const editor = $("editor");
const runBtn = $("run");
const preview = $("preview");
const status = $("status");

// (Re-)instantiate a fresh wasm module into `wasm`. Used on first load and to
// recover after a trap. instantiateStreaming needs the right MIME type; fall
// back to a plain ArrayBuffer instantiate if it's rejected.
async function loadWasm() {
  try {
    const { instance } = await WebAssembly.instantiateStreaming(fetch("./caliper.wasm"), {});
    wasm = instance.exports;
  } catch {
    const bytes = await (await fetch("./caliper.wasm")).arrayBuffer();
    const { instance } = await WebAssembly.instantiate(bytes, {});
    wasm = instance.exports;
  }
}

async function init() {
  try {
    await loadWasm();
    runBtn.disabled = false;
    runBtn.textContent = "Run ▶";
    setStatus("kernel loaded", null);
    // Auto-run the first example so the page is never blank.
    loadExample("gear");
    await runScript();
  } catch (e) {
    runBtn.textContent = "kernel failed to load";
    showError(
      "Could not load caliper.wasm.\n\n" +
        "Serve this folder over HTTP (file:// will not work):\n" +
        "  python3 -m http.server -d web 8000\n\n" +
        String(e)
    );
  }
}

// Marshal a script string across the ABI and decode the framed result.
function callRun(script) {
  const enc = new TextEncoder();
  const src = enc.encode(script);

  const inPtr = wasm.cad_alloc(src.length);
  new Uint8Array(wasm.memory.buffer).set(src, inPtr);

  const resPtr = wasm.cad_run(inPtr, src.length);
  wasm.cad_free(inPtr, src.length);

  // Re-read the buffer view: cad_run may have grown (and detached) memory.
  const view = new DataView(wasm.memory.buffer);
  const payloadLen = view.getUint32(resPtr, true);
  const mem = new Uint8Array(wasm.memory.buffer, resPtr + 4, payloadLen);
  const kind = mem[0];
  const body = new TextDecoder().decode(mem.subarray(1)); // copies out of wasm mem
  wasm.cad_free(resPtr, 4 + payloadLen);

  return { kind, body };
}

async function runScript() {
  if (!wasm) return;
  const t0 = performance.now();

  let result;
  try {
    result = callRun(editor.value);
  } catch (err) {
    // A wasm trap (e.g. a kernel panic — which *aborts* on wasm32, see
    // cad-wasm's cad_run docs) throws a RuntimeError and poisons the instance:
    // every later call would also trap. Show it and re-instantiate a fresh
    // module so one bad script can't brick the page.
    setStatus("kernel trapped — restarting", "error");
    showError(
      "The kernel hit an unrecoverable error on that script and had to be " +
        "restarted.\n(A panic aborts/traps the wasm instance; it can't be " +
        "caught on wasm32.)\n\nYour script is unchanged — tweak it and Run " +
        "again.\n\n" +
        String(err)
    );
    runBtn.disabled = true;
    try {
      await loadWasm();
    } catch (e) {
      showError("Could not restart the kernel. Reload the page.\n\n" + String(e));
    } finally {
      runBtn.disabled = false;
    }
    return;
  }

  const { kind, body } = result;
  const ms = (performance.now() - t0).toFixed(1);

  if (kind === KIND.SVG) {
    renderSvg(body);
    setStatus(`rendered SVG in ${ms} ms`, "svg");
  } else if (kind === KIND.TEXT) {
    renderText(body);
    setStatus(`rendered ASCII in ${ms} ms`, "text");
  } else {
    showError(body);
    setStatus(`error in ${ms} ms`, "error");
  }
}

function renderSvg(svg) {
  // The SVG comes from cad-core's exporter (export::svg), which is the trusted
  // output boundary: it XML-escapes every user string and emits no <text>, so
  // script names can't inject markup. Even so, parse it as a standalone SVG
  // document rather than assigning innerHTML — that avoids the innerHTML sink
  // entirely (no inline-handler/script execution on insertion) and keeps this
  // robust if the exporter ever grows a <text>/label path.
  const clean = svg.replace(/<\?xml[^>]*\?>\s*/i, "");
  const doc = new DOMParser().parseFromString(clean, "image/svg+xml");
  const el = doc.querySelector("svg");
  if (!el || doc.querySelector("parsererror")) {
    showError("Could not parse the rendered SVG.");
    return;
  }
  // Let CSS size it to the pane; keep the mm viewBox for correct proportions.
  el.removeAttribute("width");
  el.removeAttribute("height");
  preview.replaceChildren(document.importNode(el, true));
}

function renderText(text) {
  preview.innerHTML = "";
  const pre = document.createElement("pre");
  pre.textContent = text;
  preview.appendChild(pre);
}

function showError(msg) {
  preview.innerHTML = "";
  const box = document.createElement("div");
  box.className = "error";
  box.textContent = msg;
  preview.appendChild(box);
}

function setStatus(text, pillKind) {
  status.innerHTML = "";
  if (pillKind) {
    const pill = document.createElement("span");
    pill.className = "pill " + pillKind;
    pill.textContent = pillKind;
    status.appendChild(pill);
  }
  const span = document.createElement("span");
  span.textContent = text;
  status.appendChild(span);
}

function loadExample(name) {
  editor.value = EXAMPLES[name];
}

// Wire up example buttons.
const examplesBar = $("examples");
for (const name of Object.keys(EXAMPLES)) {
  const b = document.createElement("button");
  b.textContent = name;
  b.addEventListener("click", () => {
    loadExample(name);
    runScript();
  });
  examplesBar.appendChild(b);
}

runBtn.addEventListener("click", runScript);
editor.addEventListener("keydown", (e) => {
  if ((e.metaKey || e.ctrlKey) && e.key === "Enter") {
    e.preventDefault();
    runScript();
  }
});

init();
