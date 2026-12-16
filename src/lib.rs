pub mod animations;
pub mod app;
pub mod components;
pub mod data;
pub mod utils;

#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
    use wasm_bindgen::JsCast;
    if let Some(el) = crate::utils::scroll::document().and_then(|d| d.get_element_by_id("app")) {
        let html_el: web_sys::HtmlElement = el.unchecked_into();
        let owner = leptos::mount::hydrate_from(html_el, app::App);
        owner.forget();
    } else {
        leptos::mount::hydrate_body(app::App);
    }
}
