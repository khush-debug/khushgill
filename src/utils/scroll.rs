#[cfg(not(feature = "ssr"))]
use wasm_bindgen::JsCast;
#[cfg(not(feature = "ssr"))]
use web_sys::{Document, ScrollBehavior, ScrollIntoViewOptions, ScrollLogicalPosition, Window};

#[inline]
pub fn clamp(v: f64, lo: f64, hi: f64) -> f64 {
    v.max(lo).min(hi)
}

#[cfg(not(feature = "ssr"))]
pub fn window() -> Option<Window> {
    web_sys::window()
}

#[cfg(not(feature = "ssr"))]
pub fn document() -> Option<Document> {
    window().and_then(|w| w.document())
}

#[cfg(not(feature = "ssr"))]
pub fn prefers_reduced_motion() -> bool {
    window()
        .and_then(|w| {
            w.match_media("(prefers-reduced-motion: reduce)")
                .ok()
                .flatten()
        })
        .map(|mql| mql.matches())
        .unwrap_or(false)
}

#[cfg(not(feature = "ssr"))]
pub fn scroll_to_selector(selector: &str) {
    let Some(doc) = document() else {
        return;
    };
    let Ok(Some(el)) = doc.query_selector(selector) else {
        return;
    };
    let opts = ScrollIntoViewOptions::new();
    opts.set_behavior(if prefers_reduced_motion() {
        ScrollBehavior::Auto
    } else {
        ScrollBehavior::Smooth
    });
    opts.set_block(ScrollLogicalPosition::Start);
    el.scroll_into_view_with_scroll_into_view_options(&opts);
}

#[cfg(not(feature = "ssr"))]
pub fn copy_text(text: &str, on_done: impl FnOnce(bool) + 'static) {
    let Some(win) = window() else {
        on_done(false);
        return;
    };
    let clipboard = win.navigator().clipboard();
    let promise = clipboard.write_text(text);
    let text_owned = text.to_string();
    wasm_bindgen_futures::spawn_local(async move {
        let res = wasm_bindgen_futures::JsFuture::from(promise).await;
        if res.is_ok() {
            on_done(true);
        } else {
            let _ = text_owned;
            on_done(false);
        }
    });
}

#[cfg(not(feature = "ssr"))]
pub fn set_body_overflow(locked: bool) {
    if let Some(doc) = document() {
        if let Some(body) = doc.body() {
            let html_body: web_sys::HtmlElement = body.unchecked_into();
            let _ = html_body
                .style()
                .set_property("overflow", if locked { "hidden" } else { "" });
        }
    }
}
