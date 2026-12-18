#![forbid(unsafe_code)]

pub mod app;
pub mod components;
pub mod pages;

include!(concat!(env!("OUT_DIR"), "/i18n/mod.rs"));

#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
    use crate::app::*;
    console_error_panic_hook::set_once();
    leptos::mount::hydrate_body(App);
}

#[cfg(feature = "csr")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn csr_main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(crate::app::App);
}
