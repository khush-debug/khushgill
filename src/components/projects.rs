use leptos::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

use crate::data::portfolio::{SelectedWorkSlide, SELECTED_WORKS};

#[component]
fn GlassFolderCard(
    slide: &'static SelectedWorkSlide,
    on_open_case_study: Callback<&'static str>,
) -> impl IntoView {
    let (open, set_open) = signal(false);
    let (menu_open, set_menu_open) = signal(false);

    let key = slide.case_study_key;
    let back_clip = "clip-path: path('M0 56A22 22 0 0 1 22 34L146 34C170 34 172 0 198 0L318 0A22 22 0 0 1 340 22L340 250A22 22 0 0 1 318 272L22 272A22 22 0 0 1 0 250Z');";
    let front_clip = "clip-path: path('M0 22A22 22 0 0 1 22 0L118 0C144 0 146 32 172 32L318 32A22 22 0 0 1 340 54L340 176A22 22 0 0 1 318 198L22 198A22 22 0 0 1 0 176Z');";
    let rim_stroke = format!("url(#{})", slide.rim_gradient_id);

    view! {
        <div
            class="gf-root"
            data-tone=slide.tone
            data-art=slide.art_preset
            data-seed=slide.seed.to_string()
            data-place="bottom-left"
            data-width="400"
            data-open=move || open.get().then_some("true")
            on:keydown=move |ev: web_sys::KeyboardEvent| {
                if ev.key() == "Escape" {
                    if menu_open.get_untracked() {
                        set_menu_open.set(false);
                    } else if open.get_untracked() {
                        set_open.set(false);
                    }
                }
            }
        >
            <div class="gf-stage">
                <div class="gf-tilt">
                    <div class="gf-shadow" aria-hidden="true"></div>

                    <div class="gf-back" style=back_clip aria-hidden="true">
                        <canvas class="gf-art" width="364" height="296" style="width: 364px; height: 296px; max-width: none;"></canvas>
                        <div class="gf-back-sheen"></div>
                    </div>
                    <svg class="gf-rim gf-back-rim" viewBox="0 0 340 272" aria-hidden="true">
                        <path d="M0 56A22 22 0 0 1 22 34L146 34C170 34 172 0 198 0L318 0A22 22 0 0 1 340 22L340 250A22 22 0 0 1 318 272L22 272A22 22 0 0 1 0 250Z"></path>
                    </svg>

                    <div class="gf-front" style=front_clip>
                        <div class="gf-tint" aria-hidden="true"></div>
                        <div class="gf-spec" aria-hidden="true"></div>
                        <svg class="gf-rim gf-front-rim" viewBox="0 0 340 198" aria-hidden="true">
                            <defs>
                                <linearGradient id=slide.rim_gradient_id x1="0" y1="0" x2="0" y2="1">
                                    <stop offset="0" stop-color="#fff" stop-opacity="0.95"></stop>
                                    <stop offset="0.35" stop-color="#fff" stop-opacity="0.35"></stop>
                                    <stop offset="1" stop-color="#fff" stop-opacity="0.12"></stop>
                                </linearGradient>
                            </defs>
                            <path
                                d="M0 22A22 22 0 0 1 22 0L118 0C144 0 146 32 172 32L318 32A22 22 0 0 1 340 54L340 176A22 22 0 0 1 318 198L22 198A22 22 0 0 1 0 176Z"
                                stroke=rim_stroke
                            ></path>
                        </svg>
                        <button
                            type="button"
                            class="gf-hit"
                            aria-expanded=move || if open.get() { "true" } else { "false" }
                            aria-label=format!("Open {}, 4 items", slide.title)
                            on:click=move |ev| {
                                ev.stop_propagation();
                                set_open.update(|v| *v = !*v);
                                set_menu_open.set(false);
                            }
                        ></button>
                        <div class="gf-label">
                            <span class="gf-title">{slide.folder_title}</span>
                            <span class="gf-meta">{slide.folder_meta}</span>
                        </div>
                    </div>

                    <div
                        class="gf-files"
                        role="list"
                        aria-label=format!("{} files", slide.title)
                        prop:inert=move || !open.get()
                    >
                        {slide.sheets
                            .iter()
                            .map(|sheet| {
                                let sheet_style = format!(
                                    "--gf-slot: {}; --gf-depth: {}; --gf-jx: {}; --gf-jr: {}; z-index: {};",
                                    sheet.slot, sheet.depth, sheet.jx, sheet.jr, sheet.z_index
                                );
                                let cs_key = sheet.case_study_key;
                                view! {
                                    <div role="listitem" class="gf-sheet-slot">
                                        <div class="gf-sheet" style=sheet_style>
                                            <span class="gf-sheet-head">
                                                <span class="gf-sheet-name">{sheet.name}</span>
                                                <span class="gf-sheet-meta">{sheet.meta}</span>
                                            </span>
                                            <div class="gf-sheet-content-preview">
                                                <p>{sheet.summary}</p>
                                                {if sheet.is_action_sheet {
                                                    let is_internal = sheet.action_url.starts_with('#');
                                                    view! {
                                                        <div class="flex items-center gap-2 pt-2">
                                                            <button
                                                                type="button"
                                                                data-open-case-study=cs_key
                                                                class="text-[11px] font-mono font-semibold uppercase tracking-wider text-[#202522] hover:text-[#176B5B] px-3 py-1 rounded-full border border-[#DADDD7] bg-[#FAF9F6] transition-colors"
                                                                on:click=move |ev| {
                                                                    ev.stop_propagation();
                                                                    on_open_case_study.run(cs_key);
                                                                }
                                                            >
                                                                "Case Study"
                                                            </button>
                                                            <a
                                                                href=sheet.action_url
                                                                target=if is_internal { "" } else { "_blank" }
                                                                rel=if is_internal { "" } else { "noopener noreferrer" }
                                                                class="text-[11px] font-mono font-bold uppercase tracking-wider text-white bg-[#176B5B] hover:bg-[#105044] px-3 py-1 rounded-full flex items-center gap-1 transition-colors"
                                                            >
                                                                <span>{sheet.action_label}</span>
                                                                <span>"↗"</span>
                                                            </a>
                                                        </div>
                                                    }
                                                        .into_any()
                                                } else {
                                                    view! {
                                                        <div class="flex gap-1.5 pt-1">
                                                            {sheet
                                                                .chips
                                                                .iter()
                                                                .map(|&chip| {
                                                                    view! { <span class="gf-badge-chip">{chip}</span> }
                                                                })
                                                                .collect_view()}
                                                        </div>
                                                    }
                                                        .into_any()
                                                }}
                                            </div>
                                        </div>
                                    </div>
                                }
                            })
                            .collect_view()}
                    </div>

                    <button
                        type="button"
                        class="gf-key gf-key--more"
                        aria-label=format!("More options for {}", slide.title)
                        aria-haspopup="menu"
                        aria-expanded=move || if menu_open.get() { "true" } else { "false" }
                        on:click=move |ev| {
                            ev.stop_propagation();
                            set_menu_open.update(|v| *v = !*v);
                        }
                    >
                        <svg class="gf-glyph gf-glyph--more" viewBox="0 0 30 12" aria-hidden="true">
                            <rect x="1" y="1.5" width="8" height="9" rx="3.4"></rect>
                            <rect x="11" y="1.5" width="8" height="9" rx="3.4"></rect>
                            <rect x="21" y="1.5" width="8" height="9" rx="3.4"></rect>
                        </svg>
                    </button>

                    <div
                        role="menu"
                        aria-label=format!("{} options", slide.title)
                        class="gf-menu"
                        data-open=move || menu_open.get().then_some("true")
                    >
                        <button
                            type="button"
                            role="menuitem"
                            class="gf-menu-item"
                            on:click=move |ev| {
                                ev.stop_propagation();
                                set_open.update(|v| *v = !*v);
                                set_menu_open.set(false);
                            }
                        >
                            "Open / Close Folder"
                        </button>
                        <button
                            type="button"
                            role="menuitem"
                            class="gf-menu-item"
                            data-open-case-study=key
                            on:click=move |ev| {
                                ev.stop_propagation();
                                set_menu_open.set(false);
                                on_open_case_study.run(key);
                            }
                        >
                            "View Case Study"
                        </button>
                        {if let Some(url) = slide.action_url {
                            view! {
                                <a
                                    href=url
                                    target="_blank"
                                    rel="noopener noreferrer"
                                    role="menuitem"
                                    class="gf-menu-item"
                                    on:click=move |_| set_menu_open.set(false)
                                >
                                    {if key == "portfolio" { "View Source ↗" } else { "Live Website ↗" }}
                                </a>
                            }
                                .into_any()
                        } else {
                            view! {
                                <a
                                    href="#contact"
                                    role="menuitem"
                                    class="gf-menu-item"
                                    on:click=move |_| set_menu_open.set(false)
                                >
                                    "Inquire Studio ↗"
                                </a>
                            }
                                .into_any()
                        }}
                    </div>
                </div>
            </div>
        </div>
    }
}

#[derive(Default)]
struct CarouselDrag {
    active_pointer: Option<i32>,
    is_touch: bool,
    start_x: f64,
    start_y: f64,
    drag_start_offset: f64,
    current_offset: f64,
    max_offset: f64,
    dragging: bool,
    suppress_click: bool,
    samples: Vec<(f64, f64)>,
}

#[component]
pub fn SelectedWorksSection(on_open_case_study: Callback<&'static str>) -> impl IntoView {
    let total = SELECTED_WORKS.len();
    let (current_idx, set_current_idx) = signal(0usize);
    let (track_offset, set_track_offset) = signal(0.0f64);
    let (animate_track, set_animate_track) = signal(true);
    let (is_dragging, set_is_dragging) = signal(false);

    let viewport_ref: NodeRef<leptos::html::Div> = NodeRef::new();
    let track_ref: NodeRef<leptos::html::Div> = NodeRef::new();
    let drag_state = Rc::new(RefCell::new(CarouselDrag::default()));

    let compute_targets = move || -> (f64, Vec<f64>) {
        #[cfg(not(feature = "ssr"))]
        {
            let (Some(vp), Some(tr)) = (viewport_ref.get_untracked(), track_ref.get_untracked())
            else {
                return (0.0, vec![0.0; total]);
            };
            let vp_el: web_sys::Element = vp.into();
            let tr_el: web_sys::Element = tr.into();
            let vp_w = vp_el.client_width() as f64;
            let tr_w = tr_el.scroll_width() as f64;
            let max_off = (tr_w - vp_w).max(0.0);

            let card_w = tr_el
                .query_selector(".folder-carousel-slide")
                .ok()
                .flatten()
                .map(|c| c.get_bounding_client_rect().width())
                .unwrap_or(400.0);
            let gap = crate::utils::scroll::window()
                .and_then(|w| w.get_computed_style(&tr_el).ok().flatten())
                .and_then(|cs| cs.get_property_value("column-gap").ok())
                .and_then(|v| v.trim_end_matches("px").parse::<f64>().ok())
                .unwrap_or(24.0);
            let step = (card_w + gap).max(1.0);
            let targets = (0..total)
                .map(|i| ((i as f64) * step).clamp(0.0, max_off))
                .collect();
            (max_off, targets)
        }
        #[cfg(feature = "ssr")]
        {
            (0.0, vec![0.0; total])
        }
    };

    let drag_go = Rc::clone(&drag_state);
    let go_to_slide = Rc::new(move |idx: usize, animate: bool| {
        let clamped = idx.min(total.saturating_sub(1));
        let (max_off, targets) = compute_targets();
        let target = targets.get(clamped).copied().unwrap_or(0.0);
        {
            let mut st = drag_go.borrow_mut();
            st.max_offset = max_off;
            st.current_offset = target;
        }
        set_animate_track.set(animate);
        set_current_idx.set(clamped);
        set_track_offset.set(target);
    });

    let go_prev = Rc::clone(&go_to_slide);
    let go_next = Rc::clone(&go_to_slide);
    let go_nav = Rc::clone(&go_to_slide);
    let go_up = Rc::clone(&go_to_slide);
    let go_wheel = Rc::clone(&go_to_slide);
    let prev_disabled = move || current_idx.get() == 0;
    let next_disabled = move || current_idx.get() >= total - 1;

    let drag_down = Rc::clone(&drag_state);
    let drag_move = Rc::clone(&drag_state);
    let drag_up = Rc::clone(&drag_state);
    let drag_cancel = Rc::clone(&drag_state);
    let drag_click = Rc::clone(&drag_state);
    let drag_wheel = Rc::clone(&drag_state);

    let marquee_items = [(); 4];

    view! {
        <section
            id="work"
            class="min-h-screen relative z-20 teal-ambient-bg text-[#FAF9F6] font-sans overflow-x-clip border-t border-white/10"
        >
            <div class="marquee-selected-works mb-10 md:mb-14">
                <div class="marquee-selected-works__track">
                    {marquee_items
                        .iter()
                        .map(|_| {
                            view! {
                                <div class="marquee-selected-works__segment">
                                    <span class="marquee-selected-works__text">"Selected Works"</span>
                                    <span class="marquee-selected-works__dash">"—"</span>
                                </div>
                            }
                        })
                        .collect_view()}
                </div>
            </div>

            <div class="w-full px-6 md:px-10 lg:px-12 grid grid-cols-1 lg:grid-cols-12 gap-10 lg:gap-12 xl:gap-14 items-start pb-16 md:pb-24">
                <aside class="lg:col-span-4 lg:sticky lg:top-28 flex flex-col gap-5 z-10">
                    <div class="flex items-center gap-2">
                        <span class="w-2 h-2 rounded-full bg-[#2AA88F] animate-pulse"></span>
                        <span class="font-mono text-xs font-bold uppercase tracking-[0.25em] text-[#2AA88F]">
                            "02 / Selected Works"
                        </span>
                    </div>

                    <h2 class="font-sans font-black text-3xl sm:text-4xl md:text-5xl tracking-tight leading-[1.08] text-[#FAF9F6]">
                        "Crafted with purpose, engineered with precision."
                    </h2>

                    <p class="font-sans text-sm md:text-base text-[#DADDD7]/80 leading-relaxed max-w-sm">
                        "A curated selection of digital products, responsive web platforms, and brand systems built for real-world performance."
                    </p>

                    <nav class="hidden lg:flex flex-col gap-2.5 pt-6 border-t border-white/15 mt-2" aria-label="Projects Navigation">
                        <span class="font-mono text-[10px] uppercase tracking-widest text-[#DADDD7]/60 mb-1">
                            "Index & Stages"
                        </span>

                        {SELECTED_WORKS
                            .iter()
                            .map(|slide| {
                                let idx = slide.index;
                                let go_btn = Rc::clone(&go_nav);
                                view! {
                                    <button
                                        type="button"
                                        data-nav-target=idx.to_string()
                                        class="timeline-nav-btn group flex items-center justify-between text-left py-2.5 px-3 rounded-lg hover:bg-[#FAF9F6]/90 transition-all text-sm font-mono text-[#DADDD7]/80 hover:text-[#202522]"
                                        class:is-active=move || current_idx.get() == idx
                                        on:click=move |ev| {
                                            ev.prevent_default();
                                            go_btn(idx, true);
                                        }
                                    >
                                        <span class="flex items-center gap-3">
                                            <span class="text-xs text-[#2AA88F] group-hover:text-[#176B5B] transition-colors font-bold">
                                                {slide.nav_num}
                                            </span>
                                            <span class="font-sans font-semibold text-[#FAF9F6] group-hover:text-[#202522] transition-colors">
                                                {slide.nav_title}
                                            </span>
                                        </span>
                                        <span
                                            class="w-1.5 h-1.5 rounded-full transition-all nav-dot"
                                            class=("bg-[#176B5B]", move || current_idx.get() == idx)
                                            class=("bg-transparent", move || current_idx.get() != idx)
                                        ></span>
                                    </button>
                                }
                            })
                            .collect_view()}
                    </nav>
                </aside>

                <div class="lg:col-span-8 relative w-full min-w-0">
                    <div
                        node_ref=viewport_ref
                        id="folder-carousel-viewport"
                        class="folder-carousel-viewport select-none py-2 cursor-grab"
                        class:is-dragging=move || is_dragging.get()
                        on:dragstart=move |ev: web_sys::DragEvent| ev.prevent_default()
                        on:click=move |ev| {
                            let mut st = drag_click.borrow_mut();
                            if st.suppress_click {
                                ev.prevent_default();
                                ev.stop_propagation();
                                st.suppress_click = false;
                            }
                        }
                        on:pointerdown=move |ev: web_sys::PointerEvent| {
                            if ev.pointer_type() == "mouse" && ev.button() != 0 {
                                return;
                            }
                            let (max_off, _) = compute_targets();
                            let mut st = drag_down.borrow_mut();
                            if st.active_pointer.is_some() {
                                return;
                            }
                            st.active_pointer = Some(ev.pointer_id());
                            st.is_touch = ev.pointer_type() == "touch";
                            st.start_x = ev.client_x() as f64;
                            st.start_y = ev.client_y() as f64;
                            st.max_offset = max_off;
                            st.drag_start_offset = st.current_offset;
                            st.dragging = false;
                            st.samples.clear();
                            #[cfg(not(feature = "ssr"))]
                            {
                                let now = crate::utils::scroll::window()
                                    .and_then(|w| w.performance())
                                    .map(|p| p.now())
                                    .unwrap_or(0.0);
                                st.samples.push((ev.client_x() as f64, now));
                            }
                        }
                        on:pointermove=move |ev: web_sys::PointerEvent| {
                            let mut st = drag_move.borrow_mut();
                            if st.active_pointer != Some(ev.pointer_id()) {
                                return;
                            }
                            let dx = (ev.client_x() as f64) - st.start_x;
                            let dy = (ev.client_y() as f64) - st.start_y;
                            if !st.dragging {
                                if st.is_touch && dy.abs() >= 9.0 && dy.abs() > dx.abs() {
                                    st.active_pointer = None;
                                    return;
                                }
                                if dx.abs() < 9.0 {
                                    return;
                                }
                                st.dragging = true;
                                st.suppress_click = true;
                                set_is_dragging.set(true);
                                set_animate_track.set(false);
                            }
                            let effective = dx - dx.signum() * 9.0;
                            let next_off = (st.drag_start_offset - effective).clamp(0.0, st.max_offset);
                            st.current_offset = next_off;
                            set_track_offset.set(next_off);
                            #[cfg(not(feature = "ssr"))]
                            {
                                let now = crate::utils::scroll::window()
                                    .and_then(|w| w.performance())
                                    .map(|p| p.now())
                                    .unwrap_or(0.0);
                                st.samples.push((ev.client_x() as f64, now));
                                if st.samples.len() > 8 {
                                    st.samples.remove(0);
                                }
                            }
                        }
                        on:pointerup=move |ev: web_sys::PointerEvent| {
                            let was_dragging = {
                                let mut st = drag_up.borrow_mut();
                                if st.active_pointer != Some(ev.pointer_id()) {
                                    false
                                } else {
                                    let was = st.dragging;
                                    st.active_pointer = None;
                                    st.dragging = false;
                                    was
                                }
                            };
                            set_is_dragging.set(false);
                            if was_dragging {
                                let (_, targets) = compute_targets();
                                let cur = drag_up.borrow().current_offset;
                                let mut best = 0usize;
                                let mut best_dist = f64::INFINITY;
                                for (i, t) in targets.iter().enumerate() {
                                    let d = (t - cur).abs();
                                    if d < best_dist {
                                        best_dist = d;
                                        best = i;
                                    }
                                }
                                go_up(best, true);
                            }
                        }
                        on:pointercancel=move |_| {
                            let mut st = drag_cancel.borrow_mut();
                            st.active_pointer = None;
                            st.dragging = false;
                            set_is_dragging.set(false);
                        }
                        on:wheel=move |ev: web_sys::WheelEvent| {
                            let dx = ev.delta_x();
                            let dy = ev.delta_y();
                            if dx.abs() <= dy.abs() || dx.abs() < 1.0 {
                                return;
                            }
                            ev.prevent_default();
                            let (max_off, targets) = compute_targets();
                            let next_off = {
                                let mut st = drag_wheel.borrow_mut();
                                st.max_offset = max_off;
                                st.current_offset = (st.current_offset + dx).clamp(0.0, max_off);
                                st.current_offset
                            };
                            set_animate_track.set(false);
                            set_track_offset.set(next_off);
                            let mut best = 0usize;
                            let mut best_dist = f64::INFINITY;
                            for (i, t) in targets.iter().enumerate() {
                                let d = (t - next_off).abs();
                                if d < best_dist {
                                    best_dist = d;
                                    best = i;
                                }
                            }
                            if dx.abs() > 24.0 {
                                go_wheel(best, true);
                            }
                        }
                    >
                        <div
                            node_ref=track_ref
                            id="folder-carousel-track"
                            class="folder-carousel-track flex gap-6 sm:gap-8 pl-0.5 pr-6 md:pr-10 lg:pr-12 pb-4"
                            style=move || {
                                let tr = if animate_track.get() {
                                    "transform 0.45s cubic-bezier(0.22, 1, 0.36, 1)"
                                } else {
                                    "none"
                                };
                                format!(
                                    "transition: {tr}; transform: translate3d({:.2}px, 0, 0);",
                                    -track_offset.get()
                                )
                            }
                        >
                            {SELECTED_WORKS
                                .iter()
                                .map(|slide| {
                                    let cs_key = slide.case_study_key;
                                    view! {
                                        <div
                                            class="folder-carousel-slide flex-none w-[min(320px,calc(100vw-3rem))] sm:w-[390px] md:w-[440px] flex flex-col justify-between p-5 sm:p-6 rounded-2xl border border-[#DADDD7] bg-[#FAF9F6] shadow-xs transition-all hover:border-[#176B5B]/40 hover:shadow-md group"
                                            data-slide-idx=slide.index.to_string()
                                        >
                                            <div class="flex items-start justify-between gap-3 mb-3">
                                                <div>
                                                    <span class="font-mono text-xs font-bold text-[#176B5B] uppercase tracking-wider">
                                                        {slide.eyebrow}
                                                    </span>
                                                    <h3 class="font-sans font-bold text-xl sm:text-2xl text-[#202522] tracking-tight mt-0.5">
                                                        {slide.title}
                                                        {slide.title_note.map(|n| {
                                                            view! {
                                                                <span class="font-medium text-base text-[#595F5B]">{" "} {n}</span>
                                                            }
                                                        })}
                                                    </h3>
                                                </div>

                                                {if let Some(url) = slide.action_url {
                                                    view! {
                                                        <a
                                                            href=url
                                                            target="_blank"
                                                            rel="noopener noreferrer"
                                                            class="h-10 w-10 rounded-full border border-[#DADDD7] bg-white hover:bg-[#176B5B] text-[#202522] hover:text-white flex items-center justify-center transition-all duration-300 shadow-xs shrink-0 cursor-pointer"
                                                            title=slide.action_title
                                                        >
                                                            <svg class="h-4 w-4 transition-transform duration-300 group-hover:rotate-45" fill="none" stroke="currentColor" stroke-width="2" viewBox="0 0 24 24">
                                                                <path stroke-linecap="round" stroke-linejoin="round" d="M4.5 19.5l15-15m0 0H8.25m11.25 0v11.25" />
                                                            </svg>
                                                        </a>
                                                    }
                                                        .into_any()
                                                } else {
                                                    view! {
                                                        <button
                                                            type="button"
                                                            data-open-case-study=cs_key
                                                            class="h-10 w-10 rounded-full border border-[#DADDD7] bg-white hover:bg-[#176B5B] text-[#202522] hover:text-white flex items-center justify-center transition-all duration-300 shadow-xs shrink-0 cursor-pointer"
                                                            title=slide.action_title
                                                            on:click=move |_| on_open_case_study.run(cs_key)
                                                        >
                                                            <svg class="h-4 w-4 transition-transform duration-300 group-hover:rotate-45" fill="none" stroke="currentColor" stroke-width="2" viewBox="0 0 24 24">
                                                                <path stroke-linecap="round" stroke-linejoin="round" d="M4.5 19.5l15-15m0 0H8.25m11.25 0v11.25" />
                                                            </svg>
                                                        </button>
                                                    }
                                                        .into_any()
                                                }}
                                            </div>

                                            <div class="py-2 my-auto">
                                                <div class="gf-container">
                                                    <GlassFolderCard slide=slide on_open_case_study=on_open_case_study />
                                                </div>
                                            </div>

                                            <div class="flex items-center justify-between mt-3 pt-3 border-t border-[#DADDD7]/70 font-mono text-xs text-[#595F5B]">
                                                <div class="flex items-center gap-1.5">
                                                    <span class="w-1.5 h-1.5 rounded-full bg-[#176B5B]"></span>
                                                    <span>{slide.footer_tag}</span>
                                                </div>
                                                <span class="font-semibold text-[#202522]">"4 Files · Click to Open"</span>
                                            </div>
                                        </div>
                                    }
                                })
                                .collect_view()}
                        </div>
                    </div>

                    <div class="flex items-center justify-between mt-6 pt-4 border-t border-white/15">
                        <div class="flex items-center gap-3">
                            <span class="font-mono text-xs uppercase tracking-widest text-[#DADDD7]/70">"Project"</span>
                            <span class="font-mono text-sm font-bold text-[#FAF9F6]">
                                <span id="folder-carousel-counter" class="text-[#2AA88F]">
                                    {move || format!("{:02}", current_idx.get() + 1)}
                                </span>
                                " / 04"
                            </span>
                            <span class="hidden sm:inline-block text-xs font-mono text-[#DADDD7]/55 ml-2">
                                "Drag or swipe freely"
                            </span>
                        </div>

                        <div class="flex items-center gap-2">
                            <button
                                id="folder-carousel-prev"
                                type="button"
                                aria-label="Previous folder"
                                disabled=prev_disabled
                                class="h-10 w-10 rounded-full border border-white/20 bg-[#FAF9F6]/10 hover:bg-[#FAF9F6]/20 active:scale-95 disabled:opacity-30 disabled:pointer-events-none flex items-center justify-center transition-all cursor-pointer shadow-xs"
                                on:click=move |ev| {
                                    ev.prevent_default();
                                    let idx = current_idx.get_untracked().saturating_sub(1);
                                    go_prev(idx, true);
                                }
                            >
                                <svg class="h-4 w-4 text-[#FAF9F6]" fill="none" stroke="currentColor" stroke-width="2" viewBox="0 0 24 24">
                                    <path stroke-linecap="round" stroke-linejoin="round" d="M10.5 19.5L3 12m0 0l7.5-7.5M3 12h18" />
                                </svg>
                            </button>
                            <button
                                id="folder-carousel-next"
                                type="button"
                                aria-label="Next folder"
                                disabled=next_disabled
                                class="h-10 w-10 rounded-full border border-white/20 bg-[#FAF9F6]/10 hover:bg-[#FAF9F6]/20 active:scale-95 disabled:opacity-30 disabled:pointer-events-none flex items-center justify-center transition-all cursor-pointer shadow-xs"
                                on:click=move |ev| {
                                    ev.prevent_default();
                                    let idx = (current_idx.get_untracked() + 1).min(total - 1);
                                    go_next(idx, true);
                                }
                            >
                                <svg class="h-4 w-4 text-[#FAF9F6]" fill="none" stroke="currentColor" stroke-width="2" viewBox="0 0 24 24">
                                    <path stroke-linecap="round" stroke-linejoin="round" d="M13.5 4.5L21 12m0 0l-7.5 7.5M21 12H3" />
                                </svg>
                            </button>
                        </div>
                    </div>
                </div>
            </div>
        </section>
    }
}
