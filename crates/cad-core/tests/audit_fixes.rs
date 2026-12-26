// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Caliper CAD

//! Regression tests from the 2026-12-25 pre-launch audit: absurd skill
//! parameters must error cleanly instead of silently exporting a wrong part.
//! The headline case was `bore=100` on a 52 mm-OD gear exiting 0 with a
//! slicer-acceptable 100×100 ring.

use cad_core::Interpreter;

fn err(line: &str) -> String {
    let mut it = Interpreter::new();
    match it.exec_line(line) {
        Ok(msg) => panic!("`{line}` should error, got: {msg}"),
        Err(e) => e.to_string(),
    }
}

#[test]
fn gear_bore_beyond_root_errors() {
    // 24T module 2: root Ø = 2·(24 − 2.5) = 43 mm.
    let e = err("skill gear teeth=24 module=2 bore=100 thickness=6 name=g");
    assert!(e.contains("root"), "error names the root diameter: {e}");
    // Exactly at the root diameter is also an inversion, not a thin rim.
    err("skill gear teeth=24 module=2 bore=43 name=g");
}

#[test]
fn gear_valid_bore_still_works() {
    let mut it = Interpreter::new();
    it.exec_line("skill gear teeth=24 module=2 bore=5 thickness=6 name=g")
        .unwrap();
    assert!(it.scene.get("g").is_some());
    // Thin-rim but inside the root circle: still valid.
    it.exec_line("skill gear teeth=24 module=2 bore=40 name=rim")
        .unwrap();
    assert!(it.scene.get("rim").is_some());
}

#[test]
fn gear_absurd_params_error() {
    err("skill gear teeth=24 module=0 name=g");
    err("skill gear teeth=24 module=-2 name=g");
    err("skill gear teeth=24 module=2 pressure=0 name=g");
    err("skill gear teeth=24 module=2 pressure=95 name=g");
    err("skill gear teeth=24 module=2 bore=-5 name=g");
    err("skill gear teeth=24 module=2 thickness=-6 name=g");
}

#[test]
fn flange_bore_and_bolt_holes_must_fit_plate() {
    err("skill flange outer=60 bore=60 name=f");
    err("skill flange outer=60 bore=100 name=f");
    // Bolt holes breaking out of the plate edge / into the bore.
    err("skill flange outer=60 bore=20 bolt_circle=58 bolt_dia=5 name=f");
    err("skill flange outer=60 bore=20 bolt_circle=22 bolt_dia=5 name=f");
    let mut it = Interpreter::new();
    it.exec_line("skill flange name=f").unwrap();
}

#[test]
fn sprocket_pulley_cam_bore_must_fit_root() {
    err("skill sprocket teeth=17 pitch=12.7 roller=7.95 bore=100 name=s");
    err("skill pulley teeth=20 belt=GT2 bore=100 name=p");
    // Cam previously dropped an oversized bore silently.
    err("skill cam base=20 bore=50 name=c");
    let mut it = Interpreter::new();
    it.exec_line("skill sprocket name=s").unwrap();
    it.exec_line("skill pulley name=p").unwrap();
    it.exec_line("skill cam name=c").unwrap();
}
