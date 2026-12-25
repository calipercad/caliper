// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Caliper CAD

//! # cad-wasm — the browser edge for Caliper
//!
//! A thin WebAssembly wrapper around the std-only kernel ([`cad_core`]). It
//! takes a `.cad` script, runs it through the Caliper [`Interpreter`], and
//! returns either a crisp **SVG** render (for 2D designs) or the braille/ASCII
//! terminal preview as text (for 3D designs, shown in a `<pre>`), or an error.
//!
//! ## Why a raw `extern "C"` ABI (no wasm-bindgen)
//!
//! The kernel's defining constraint is *zero third-party crates*. This edge
//! keeps that promise: instead of pulling in `wasm-bindgen` and its macro/proc
//! stack, it exposes a tiny hand-written C ABI (`cad_alloc` / `cad_free` /
//! `cad_run`) that the page drives with ~30 lines of plain JavaScript. The
//! trade-off is that we marshal bytes by hand rather than getting generated
//! glue — acceptable for a single string-in/string-out entry point, and it
//! means the entire playground is pure `std` + raw WebAssembly with no build
//! tooling beyond `cargo build --target wasm32-unknown-unknown`.
//!
//! ## ABI contract
//!
//! All strings crossing the boundary are UTF-8.
//!
//! - `cad_alloc(len) -> ptr` — allocate `len` bytes in wasm memory; the host
//!   writes the script bytes there.
//! - `cad_run(ptr, len) -> ptr` — run the script at `ptr..ptr+len`. Returns a
//!   pointer to a result buffer laid out as: a little-endian `u32` payload
//!   length, then that many payload bytes. The payload's first byte is a *kind*
//!   tag — `S` (SVG), `T` (text/ASCII art), or `E` (error) — and the rest is
//!   the UTF-8 body. The host must free this buffer with `cad_free(ptr, 4 + n)`.
//! - `cad_free(ptr, len) -> ()` — free a buffer previously handed out.

use cad_core::export::{svg, Item};
use cad_core::scene::{Geometry, Scene};
use cad_core::script::Interpreter;
use std::panic::{self, AssertUnwindSafe};

/// Result kind tags (the first payload byte). Mirrored in `web/app.js`.
const KIND_SVG: u8 = b'S';
const KIND_TEXT: u8 = b'T';
const KIND_ERROR: u8 = b'E';

/// Allocate `len` bytes of wasm linear memory and hand the host a raw pointer.
///
/// Returns a thin data pointer into a leaked, exactly-`len`-sized boxed slice.
/// The host fills it (e.g. with the script's UTF-8 bytes) and must eventually
/// release it with [`cad_free`] passing the same `len`.
///
/// # Safety
/// The returned pointer is owned by the caller until passed back to
/// [`cad_free`] (or consumed by [`cad_run`], which frees nothing it is given).
#[no_mangle]
pub extern "C" fn cad_alloc(len: usize) -> *mut u8 {
    let buf = vec![0u8; len].into_boxed_slice();
    Box::into_raw(buf) as *mut u8
}

/// Free a buffer previously produced by [`cad_alloc`] or returned by
/// [`cad_run`]. `len` must be the exact byte length that buffer was created
/// with (for a [`cad_run`] result, `4 + payload_len`).
///
/// # Safety
/// `ptr` must be a non-null pointer returned by this module's allocators and
/// not already freed; `len` must match its original length exactly.
#[no_mangle]
pub unsafe extern "C" fn cad_free(ptr: *mut u8, len: usize) {
    if ptr.is_null() {
        return;
    }
    let slice = std::slice::from_raw_parts_mut(ptr, len);
    drop(Box::from_raw(slice as *mut [u8]));
}

/// Run the UTF-8 `.cad` script in `ptr..ptr+len` and return a result buffer.
///
/// Layout of the returned buffer: `[u32 little-endian payload_len][payload]`,
/// where `payload[0]` is a kind tag (`S`/`T`/`E`) and `payload[1..]` is the
/// UTF-8 body. Free it with `cad_free(ret, 4 + payload_len)`.
///
/// The [`catch_unwind`](std::panic::catch_unwind) below is **only effective on
/// unwinding targets** (the native build and the host test suite), where it
/// turns a kernel panic into an error payload. On the shipped browser target
/// `wasm32-unknown-unknown`, panics *abort* (unwinding is unavailable, so
/// `panic = "unwind"` can't be selected and `catch_unwind` never returns
/// `Err`): a panicking kernel path **traps the whole wasm instance**, and this
/// function does not return. Recovering from that is the host page's job — it
/// wraps the call in `try`/`catch` and re-instantiates the module (see
/// `web/app.js`), so one bad script can't permanently brick the playground.
///
/// # Safety
/// `ptr`/`len` must describe a valid, initialized byte range in wasm memory.
#[no_mangle]
pub unsafe extern "C" fn cad_run(ptr: *const u8, len: usize) -> *mut u8 {
    let src = {
        let bytes = std::slice::from_raw_parts(ptr, len);
        String::from_utf8_lossy(bytes).into_owned()
    };

    // Catches panics on native/test only; on wasm a panic has already aborted
    // the instance before this could observe it (see the note above).
    let (kind, body) = match panic::catch_unwind(AssertUnwindSafe(|| run_script(&src))) {
        Ok(result) => result,
        Err(_) => (
            KIND_ERROR,
            "internal error: the script triggered a kernel panic".to_string(),
        ),
    };

    pack(kind, &body)
}

/// Interpret `src` and choose the best available visual output.
///
/// Preference order: a crisp SVG of every 2D shape in the scene; otherwise the
/// interpreter's own braille/ASCII output (which covers 3D meshes too); on an
/// interpreter error, the error text.
fn run_script(src: &str) -> (u8, String) {
    let mut it = Interpreter::new();
    match it.exec_script(src) {
        Ok(text) => match scene_to_svg(&it.scene) {
            Some(svg) => (KIND_SVG, svg),
            None if text.trim().is_empty() => (
                KIND_TEXT,
                "(script ran, but produced nothing to display — add a `render` line \
                 or some 2D geometry)"
                    .to_string(),
            ),
            None => (KIND_TEXT, text),
        },
        Err(e) => (KIND_ERROR, e.to_string()),
    }
}

/// Build an SVG from every 2D [`Shape`](cad_core::geom2d::Shape) entity in the
/// scene, preserving each entity's layer/role so cutter colors survive. Returns
/// `None` when the scene holds no 2D shapes (e.g. a purely 3D design), signaling
/// the caller to fall back to the ASCII render.
fn scene_to_svg(scene: &Scene) -> Option<String> {
    let items: Vec<Item> = scene
        .entities
        .iter()
        .filter_map(|e| match &e.geom {
            Geometry::Shape(s) => Some(Item {
                name: e.name.as_str(),
                shape: s,
                layer: e.layer.as_deref(),
                role: e.role.as_deref(),
            }),
            Geometry::Mesh(_) => None,
        })
        .collect();
    if items.is_empty() {
        return None;
    }
    Some(svg::to_svg(&items, scene.units.to_mm()))
}

/// Frame a `(kind, body)` result into the ABI buffer `[u32 len][kind][body...]`
/// and leak it as a thin pointer for the host to read and then [`cad_free`].
fn pack(kind: u8, body: &str) -> *mut u8 {
    let payload_len = 1 + body.len();
    let mut buf = Vec::with_capacity(4 + payload_len);
    buf.extend_from_slice(&(payload_len as u32).to_le_bytes());
    buf.push(kind);
    buf.extend_from_slice(body.as_bytes());
    let boxed = buf.into_boxed_slice();
    Box::into_raw(boxed) as *mut u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_d_script_yields_svg() {
        let (kind, body) = run_script("units mm\nrect 40 20 name=r\ncircle 6 name=hole\n");
        assert_eq!(kind, KIND_SVG);
        assert!(body.contains("<svg"));
        assert!(body.contains("<circle") || body.contains("<path"));
    }

    #[test]
    fn three_d_script_falls_back_to_text() {
        let (kind, body) = run_script("units mm\nbox 40 40 20 name=b\nrender mode=hlr\n");
        assert_eq!(kind, KIND_TEXT);
        assert!(!body.is_empty());
    }

    #[test]
    fn bad_script_yields_error() {
        let (kind, body) = run_script("this-is-not-a-command 1 2 3\n");
        assert_eq!(kind, KIND_ERROR);
        assert!(!body.is_empty());
    }

    #[test]
    fn empty_scene_reports_nothing_to_show() {
        let (kind, body) = run_script("# just a comment\n");
        assert_eq!(kind, KIND_TEXT);
        assert!(body.contains("nothing to display"));
    }

    #[test]
    fn pack_roundtrip_layout() {
        let ptr = pack(KIND_SVG, "hi");
        unsafe {
            let len_bytes = std::slice::from_raw_parts(ptr, 4);
            let payload_len =
                u32::from_le_bytes([len_bytes[0], len_bytes[1], len_bytes[2], len_bytes[3]])
                    as usize;
            assert_eq!(payload_len, 3); // 1 kind byte + "hi"
            let payload = std::slice::from_raw_parts(ptr.add(4), payload_len);
            assert_eq!(payload[0], KIND_SVG);
            assert_eq!(&payload[1..], b"hi");
            cad_free(ptr, 4 + payload_len);
        }
    }
}
