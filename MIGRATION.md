# Portfolio Rust Migration Plan & Technical Log

- **Source Project**: `/Users/khushmansingh/Khushman-Gill` (`https://khushgill.vercel.app/`)
- **Target Project**: `/Users/khushmansingh/portfolio-rust`
- **Architecture**: Leptos (`0.7`) WebAssembly CSR + Build-Time Static HTML Prerendering + Native WebGL / `web-sys` Scroll & Animation Engine
- **Build / Bundler**: `trunk` (static SPA/SSG bundle to `dist/`) configured for Vercel edge delivery

---

## Phase 1 — Existing Project Audit

### 1. Pages & Routes
- `/` (`index.html`): Single-page editorial portfolio containing 11 vertical sections + overlay curtain menu + case study modal + toast bar.
- `/portal` (`portal.html`): Standalone experimental Three.js WebGL shader canvas ("Perspective Tunnel" demo). Note: primary navigation routes stay on `/`, while `/portal` can be preserved cleanly as a static route or optional Leptos route.

### 2. Section Order & Visual Architecture
1. **Sticky Header (`<header>`)**: Left serif brand (`Khushman Gill`), center nav links (`Work`, `Services`, `My approach`), right teal button (`Let's talk ↗`) + mobile circular hamburger (`#menu-toggle`).
2. **Fullscreen Curtain Menu (`#fullscreen-menu`)**: Fixed clip-path overlay with numbered items (`01 Services`, `02 Selected Works`, `03 My approach`, `04 FAQs`, `05 Contact`), Close button, bottom social/copy-email links.
3. **Hero (`#hero`)**: Full-width banner (`hero-banner.png`), Stomp-animated display `<h1>` ("Websites, *graphics* & identities."), CTA row (`View my work ↗`, `Start a project`), 4-column service strip, and **Projects** dual interactive 3D-tilt MacBook showcase cards (`Supreme Infosys` `lallycomputers.vercel.app`, `Slyphe` `slyphe.vercel.app`).
4. **Core Services (`#about`)**: Teal-ambient dark surface (`#202522` + radial `#176B5B` glow), 5-card 3D perspective draggable carousel (`UI/UX Design`, `Web Development`, `Graphic Design`, `Brand Strategy`, `Collaboration`) with prev/next arrows and dot indicators.
5. **Who Am I — 360° Scroll-Scrubbed Character (`#who-am-i`)**: Pinned sticky viewport runway right before `#work`, left side cropping & WebGL-grading `public/videos/Khushman-360.mp4` (`#202522` charcoal / `#176B5B` deep teal palette) synced bidirectionally `0° ↔ 360°` to scroll progress, right side displaying `Who am I?`, bio card, and `Figma` / `Photoshop` / `Illustrator` tool row.
6. **Selected Works (`#work`)**: Infinite scrolling marquee (`Selected Works —`), sticky left index sidebar (`01`..`04`), horizontal draggable/swipeable carousel of 4 interactive Glass Folder cards (`Supreme Infosys`, `Personal Portfolio`, `Slyphe`, `Graphic Design`) with domain-warped procedural liquid canvas art, opening glass lid, fanning files, `···` dropdown menu, keyboard arrows, and project counter (`01 / 04`).
7. **Featured Showcase: Mikey CCM (`#mikey-ccm`)**: Light Cream (`#FAF9F6`) card on `.teal-ambient-bg` with `Open Live Website ↗` (`https://mikeyccm.vercel.app/`) and 4 showcase panels (`01 Overview`, `02 Visual Identity`, `03 Interactions`, `04 Mobile Design`).
8. **Why Work With Me (`#philosophy`)**: Asymmetric 12-col bento grid (`Designed around your goals`, `One point of contact`, `Care through completion`) + interactive 5-step process jump bar (`Understand · Plan · Create · Review · Deliver`).
9. **5-Step Interactive Process Deck (`#process-stack`)**: `5 * 100svh` sticky deck with drifting `How It Works` marquee and physics-curled segmented 3D cards (`01 Understand` .. `05 Deliver`).
10. **Editorial Statement (`#scroll-fill-headline`)**: Warm White (`#FAF9F6`) contrast band with word-by-word scroll-scrubbed ink opacity fill (`"Five clear steps built around every detail"`) + drifting/rotating accent objects (`object-plane.jpg`, `object-compass.jpg`).
11. **FAQs (`#faq`)**: Background studio photo (`faq-bg.jpg`) with frosted veil, sticky left photo CTA card (`Have a project in mind?`), right 5-item accordion (`is-open` default on item 1).
12. **Contact (`#contact`)**: Profile card (`khushman.jpg`, 1-click Copy Email with toast, Gmail compose + Instagram links), Capabilities card, and `FormSubmit.co` async JSON inquiry form (`kgill3662@gmail.com`) with `mailto:` fallback.
13. **Curtain Footer Reveal (`#footer-reveal-wrapper`)**: Scroll-linked parallax (`-50% -> 0%`), scale (`0.8 -> 1.0`) and opacity (`0 -> 1`) on giant `KHUSHMAN` display wordmark + Identification/Channels columns.
14. **Case Study Modal (`#project-modal`)** & **Toast Notification (`#toast`)**.

### 3. Design Tokens
- Background Charcoal: `#202522`, Dark Card: `#161A18`
- Warm White Surface: `#FAF9F6`, Light Stone: `#F0EFEB`, Soft Grey Border: `#DADDD7`
- Slate Muted Ink: `#595F5B`
- Deep Teal: `#176B5B`, Dark Teal Hover: `#105044`, Accent Light Teal: `#2AA88F`
- Fonts: `Host Grotesk`, `Inter`, `Playfair Display`, `JetBrains Mono`

### 4. Technical Limitations & Engineering Decisions
- **Vercel Static Deployment vs `cargo-leptos` SSR**: `vercel.json` serves static files without running a persistent Rust server binary. Therefore we use **Leptos `0.7` (`ssr` + `hydrate`) with Trunk (`dist/`)** plus a Rust **build-time SSG prerenderer** (`src/bin/ssg.rs`) run by Trunk `post_build` (or fallback hydration mount) so initial `index.html` contains full semantic SEO HTML immediately at first byte while WASM hydrates seamlessly in-browser.
- **No Tailwind Runtime JIT**: All CSS rules live in `style/main.css` (combining utility classes + component styles) with zero render-blocking JIT script, optimizing LCP and INP.
- **Scroll Smoothness & Video Scrubbing**: `public/videos/Khushman-360.mp4` (`1920x1080`, `5.0s` H.264) uses a Rust `web-sys` RAF seek queue (`!video.seeking` + `seeked` listener + lerp easing) driving our WebGL fragment shader (`<canvas>`), cropping & remapping brown tones to `#202522` / `#176B5B` with `prefers-reduced-motion` static fallback.

---

## Migration Phase Log
- [x] Phase 1 — Existing project audit & asset catalog completed.
- [x] Phase 2 — Rust toolchain setup (`rustc 1.100.1`, `cargo 1.100.1`, `wasm32-unknown-unknown`, `trunk 0.22.2`) & Cargo/Trunk scaffold.
- [x] Phase 3 — Modular Leptos components & structured `src/data/portfolio.rs` content.
- [x] Phase 4 — Complete CSS & design parity styling (`style/main.css` via Tailwind + custom component stylesheets).
- [x] Phase 5 — Interactive animations, procedural Rust glass folders (`glass_folder_art.rs`), carousels, modal, contact form in Rust/`web-sys`.
- [x] Phase 6 — Scroll-controlled `360°` character WebGL rotation in Rust/`web-sys` (`public/videos/Khushman-360.mp4`).
- [x] Phase 7 — Multi-viewport responsive check (`320px`..`2560px` — 11/11 widths zero overflow in Chrome DevTools).
- [x] Phase 8 — Performance (`wasm-opt -Oz`, LTO, 26x/15x/4x image compression, precompiled static CSS, SSG HTML pre-rendering), SEO & accessibility (`robots.txt`, `sitemap.xml`).
- [x] Phase 9 — `cargo fmt`, `cargo check`, `cargo clippy -- -D warnings`, `cargo test` (5/5 passed), `trunk build --release`, and live headless Chrome DevTools interaction/scroll verification completed with 0 console errors.
- [x] Phase 10 — Local production bundle (`dist/`) & `vercel.json` ready (not deployed to production pending explicit user approval).

## Final Verification Notes
- Initial hydration audit caught a `default = ["csr"]` Cargo feature overlap causing `mount_to_body` to duplicate the pre-rendered DOM, and a CSS cascade order issue keeping `#menu-toggle` visible on desktop. Both were resolved (`default = []` + `#app` hydration root + `@layer components` utility order) and re-verified in Google Chrome DevTools.
- Noticeable asset optimization: compressed `lally-computers.png` (`6.6M` -> `254K`), `slyphe.png` (`5.3M` -> `358K`), and `hero-banner.png` (`2.3M` -> `564K`) to retina `1920px` JPEGs without changing aspect ratios or visual styling.
- Lighthouse CLI was not installed locally, so Core Web Vitals/Lighthouse scores were not benchmarked automatically; observed production artifacts are `100 KB` SSR HTML, `83 KB` minified CSS, `58 KB` JS glue, and `542 KB` (`226 KB` gzipped) optimized WASM.

