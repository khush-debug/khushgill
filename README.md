# Khushman Singh Gill — Portfolio (Rust + Leptos + WebAssembly)

A faithful technical migration of [https://khushgill.vercel.app/](https://khushgill.vercel.app/) into Rust, Leptos (`0.7`), WebAssembly, and CSS, designed for static edge hosting on Vercel.

## Architecture Overview

- **Framework**: [Leptos 0.7](https://leptos.dev/) (`ssr` + `hydrate`) compiled to WebAssembly (`wasm32-unknown-unknown`) via [Trunk](https://trunkrs.dev/).
- **Static Site Generation + Hydration**: `src/bin/ssg.rs` runs during `Trunk.toml` `post_build`, pre-rendering all semantic HTML sections directly into `dist/index.html` while `portfolio-rust.wasm` hydrates client signals cleanly on load.
- **Zero Render-Blocking Utility JS**: All Tailwind utility styles are compiled ahead of time into `style/main.css` (`tailwindcss`), alongside the custom editorial, carousel, FAQ, Glass Folder, and 360° character styles.
- **Rust / `web-sys` Animation Engine** (`src/animations/engine.rs` & `src/animations/glass_folder_art.rs`):
  - **Scroll-Controlled 360° Character (`#who-am-i`)**: WebGL fragment shader over `public/videos/Khushman-360.mp4`, isolating the character + halftone orb and grading the palette to Charcoal (`#202522`) and Deep Teal (`#176B5B`) with bidirectional forward/reverse scroll sync and `prefers-reduced-motion` fallback.
  - **Procedural Glass Folder Art**: Pure-Rust domain-warped FBM liquid & streak canvas generator (`glass_folder_art.rs`).
  - **Physics StepStack (`#process-stack`)**: 5-step damped spring 3D curl deck (`Understand · Plan · Create · Review · Deliver`).
  - **3D MacBook Tilt, Scroll-Fill Editorial Statement, Curtain Footer Reveal, Draggable/Swipeable Glass Folder Carousel, Services 3D Perspective Slider, Case Study Modal & FormSubmit.co Contact Form**.

## Directory Layout

```text
portfolio-rust/
├── Cargo.toml
├── Trunk.toml
├── MIGRATION.md
├── vercel.json
├── tailwind.config.js
├── index.html
├── src/
│   ├── lib.rs
│   ├── main.rs
│   ├── bin/ssg.rs
│   ├── app.rs
│   ├── animations/
│   │   ├── engine.rs
│   │   └── glass_folder_art.rs
│   ├── components/
│   │   ├── navigation.rs
│   │   ├── hero.rs
│   │   ├── about.rs
│   │   ├── services.rs
│   │   ├── character.rs
│   │   ├── projects.rs
│   │   ├── mikey_ccm.rs
│   │   ├── philosophy.rs
│   │   ├── process_stack.rs
│   │   ├── scroll_fill.rs
│   │   ├── faq.rs
│   │   ├── contact.rs
│   │   ├── footer.rs
│   │   └── modal.rs
│   ├── data/portfolio.rs
│   └── utils/scroll.rs
├── public/
│   ├── images/
│   ├── videos/Khushman-360.mp4
│   ├── icons/
│   ├── robots.txt
│   └── sitemap.xml
└── style/main.css
```

## Local Development (macOS)

1. Ensure Rust, `wasm32-unknown-unknown`, and `trunk` are installed:
   ```sh
   export PATH="$HOME/.cargo/bin:$PATH"
   rustc --version
   trunk --version
   ```
2. Run the local dev server with live reload:
   ```sh
   trunk serve --open
   ```
3. Run quality checks & tests:
   ```sh
   cargo fmt --check
   cargo check --target wasm32-unknown-unknown --no-default-features --features hydrate
   cargo check --no-default-features --features ssr
   cargo clippy --target wasm32-unknown-unknown --no-default-features --features hydrate -- -D warnings
   cargo test
   ```

## Production Build & Vercel Deployment

Build optimized release artifacts (`.wasm` with LTO + `wasm-opt -Oz`, pre-rendered `dist/index.html`, static media under `dist/public/`):

```sh
trunk build --release
```

Deploy `dist/` cleanly with Vercel CLI (`vercel.json` sets `"outputDirectory": "dist"`, `"buildCommand": "trunk build --release"`, `Content-Type: application/wasm`, and immutable caching headers):

```sh
npx --no-install vercel --prod --prebuilt
```
*(Or connect the repository to Vercel / GitHub Actions running `trunk build --release` and uploading `.vercel/output` or `dist/`.)*
