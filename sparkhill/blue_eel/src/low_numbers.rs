//! Keeps the split parts (`src/parts.rs`) out of a first visit.
//!
//! The splitter in dioxus-cli 0.7.10 mixes up two sets of numbers in the
//! linker's file: it takes the number of a function type, which a call
//! through a pointer names, for the number of a symbol. The app has under
//! 30 such types, numbered from 0. When a part's entry is a symbol with one
//! of those numbers, the splitter thinks the main file uses the whole part,
//! and puts it back: a first visit grew from about 550 KB to 850 KB.
//!
//! The linker numbers what this crate imports from JavaScript before the
//! parts' entries, so these 32 imports push the entries past every type's
//! number. They are never called, and cost about 100 bytes compressed. The
//! release stops if the numbers ever meet again (`split_check` in
//! `../blue_eel_cloudflare`); then add more here. Delete this file once the
//! splitter reads types as types.

use wasm_bindgen::prelude::wasm_bindgen;

macro_rules! imports {
    ($($name:ident)*) => {
        #[wasm_bindgen]
        extern "C" {
            $(#[wasm_bindgen(js_namespace = Date, js_name = now)]
            fn $name() -> f64;)*
        }

        #[inline(never)]
        fn never_called() {
            $($name();)*
        }
    };
}

imports! {
    n00 n01 n02 n03 n04 n05 n06 n07 n08 n09 n10 n11 n12 n13 n14 n15
    n16 n17 n18 n19 n20 n21 n22 n23 n24 n25 n26 n27 n28 n29 n30 n31
}

/// Makes the compiler keep the imports, which it drops when nothing could
/// call them.
pub fn take() {
    if std::hint::black_box(false) {
        never_called();
    }
}
