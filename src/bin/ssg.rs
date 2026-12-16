//! Build-time Static Site Generator for SEO HTML prerendering into Trunk's `dist/index.html`.
//! Uses `SsrSharedContext` so hydration keys (`<!--hk=...-->`) match `leptos::mount::hydrate_body`.

use std::sync::Arc;

use hydration_context::SsrSharedContext;
use leptos::prelude::*;
use leptos::tachys::view::RenderHtml;
use portfolio_rust::app::App;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let target = args.get(1).map(String::as_str).unwrap_or("dist/index.html");

    let template = std::fs::read_to_string(target)
        .unwrap_or_else(|e| panic!("Failed to read built Trunk HTML at {target}: {e}"));

    let owner = Owner::new_root(Some(Arc::new(SsrSharedContext::new())));
    let rendered = owner.with(|| view! { <App /> }.into_view().to_html());

    let updated = if template.contains("<!--SSG_BODY-->") {
        template.replacen("<!--SSG_BODY-->", &rendered, 1)
    } else if template.contains("<body>") {
        template.replacen("<body>", &format!("<body>{rendered}"), 1)
    } else {
        panic!("Missing injection marker in {target}");
    };

    std::fs::write(target, updated).expect("Failed to write prerendered HTML");
    println!("SSG prerendered {} bytes into {}", rendered.len(), target);
}
