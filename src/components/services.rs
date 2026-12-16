use leptos::prelude::*;

use crate::components::about::AboutHeader;
use crate::data::portfolio::SERVICES;

fn circular_offset(idx: usize, current: usize, total: usize) -> isize {
    if total == 0 {
        return 0;
    }
    let mut offset = idx as isize - current as isize;
    let half = (total as isize) / 2;
    if offset > half {
        offset -= total as isize;
    } else if offset < -half {
        offset += total as isize;
    }
    offset
}

fn card_transform_style(offset: isize, is_mobile: bool) -> (String, f64, isize) {
    let abs_o = offset.abs();
    let dir = offset.signum() as f64;
    let abs_f = abs_o as f64;

    let mut tx = (offset as f64) * 290.0;
    let mut tz = -abs_f * 130.0;
    let mut ry = -(offset as f64) * 22.0;
    let scale = (1.0 - abs_f * 0.14).max(0.65);
    let mut opacity = 1.0 - abs_f * 0.25;

    if is_mobile {
        tx = (offset as f64) * 210.0;
        tz = -abs_f * 100.0;
        ry = -(offset as f64) * 16.0;
    }

    if abs_o > 2 {
        opacity = 0.0;
        tx = dir * 800.0;
    }

    let z_index = 20 - abs_o;
    let transform = format!("translate3d({tx}px, 0, {tz}px) rotateY({ry}deg) scale({scale})");
    (transform, opacity.max(0.0), z_index)
}

#[component]
pub fn ServicesSection() -> impl IntoView {
    let total = SERVICES.len();
    let (current, set_current) = signal(0usize);
    let (drag_start_x, set_drag_start_x) = signal(None::<f64>);
    let (is_mobile, _set_is_mobile) = signal(false);

    #[cfg(not(feature = "ssr"))]
    {
        let set_is_mobile = _set_is_mobile;
        Effect::new(move |_| {
            if let Some(win) = crate::utils::scroll::window() {
                if let Ok(w) = win.inner_width() {
                    if let Some(px) = w.as_f64() {
                        set_is_mobile.set(px <= 768.0);
                    }
                }
            }
        });
    }

    let prev = move |_| {
        set_current.update(|c| {
            *c = if *c == 0 { total - 1 } else { *c - 1 };
        });
    };
    let next = move |_| {
        set_current.update(|c| {
            *c = (*c + 1) % total;
        });
    };

    view! {
        <section id="about" class="w-full relative z-20 teal-ambient-bg text-[#FAF9F6] py-24 md:py-32 px-6 md:px-16 lg:px-24 border-t border-white/10">
            <div class="max-w-6xl mx-auto">
                <AboutHeader />

                <div class="services-carousel-wrapper">
                    <div
                        class="services-carousel-track"
                        on:mousedown=move |ev| set_drag_start_x.set(Some(ev.client_x() as f64))
                        on:mouseup=move |ev| {
                            if let Some(start) = drag_start_x.get_untracked() {
                                let diff = start - (ev.client_x() as f64);
                                if diff > 45.0 {
                                    set_current.update(|c| *c = (*c + 1) % total);
                                } else if diff < -45.0 {
                                    set_current.update(|c| *c = if *c == 0 { total - 1 } else { *c - 1 });
                                }
                                set_drag_start_x.set(None);
                            }
                        }
                        on:touchstart=move |ev| {
                            if let Some(touch) = ev.touches().item(0) {
                                set_drag_start_x.set(Some(touch.client_x() as f64));
                            }
                        }
                        on:touchend=move |ev| {
                            if let Some(start) = drag_start_x.get_untracked() {
                                if let Some(touch) = ev.changed_touches().item(0) {
                                    let diff = start - (touch.client_x() as f64);
                                    if diff > 45.0 {
                                        set_current.update(|c| *c = (*c + 1) % total);
                                    } else if diff < -45.0 {
                                        set_current.update(|c| *c = if *c == 0 { total - 1 } else { *c - 1 });
                                    }
                                }
                                set_drag_start_x.set(None);
                            }
                        }
                    >
                        {SERVICES
                            .iter()
                            .map(|card| {
                                let idx = card.index;
                                view! {
                                    <div
                                        class="services-card-3d"
                                        class:is-active=move || current.get() == idx
                                        data-service-idx=idx.to_string()
                                        style=move || {
                                            let off = circular_offset(idx, current.get(), total);
                                            let (tf, op, zi) = card_transform_style(off, is_mobile.get());
                                            let pe = if off.abs() > 2 { "none" } else { "auto" };
                                            format!("transform: {tf}; opacity: {op}; z-index: {zi}; pointer-events: {pe};")
                                        }
                                        on:click=move |ev| {
                                            if current.get_untracked() != idx {
                                                ev.prevent_default();
                                                set_current.set(idx);
                                            }
                                        }
                                    >
                                        <div class="space-y-3">
                                            <div class="font-mono text-[11px] font-bold text-[#176B5B] uppercase tracking-widest">
                                                {card.eyebrow}
                                            </div>
                                            <h3 class="font-sans font-black text-2xl md:text-3xl tracking-tight text-[#FAF9F6]">
                                                {card.title}
                                            </h3>
                                            <p class="font-sans text-xs md:text-sm text-[#DADDD7]/80 leading-relaxed font-normal">
                                                {card.description}
                                            </p>
                                        </div>

                                        <div class="flex items-center gap-4 pt-6 border-t border-white/10 mt-auto">
                                            <div class="services-card-art">
                                                <img src=card.icon_src alt=card.icon_alt loading="lazy" decoding="async" />
                                            </div>
                                            <div class="services-pill-stack">
                                                {card.pills
                                                    .iter()
                                                    .map(|&pill| {
                                                        view! { <span class="services-pill-item">{pill}</span> }
                                                    })
                                                    .collect_view()}
                                            </div>
                                        </div>
                                    </div>
                                }
                            })
                            .collect_view()}
                    </div>

                    <div class="services-carousel-nav">
                        <button type="button" class="services-nav-arrow" data-carousel-prev="" aria-label="Previous service" on:click=prev>
                            "←"
                        </button>
                        <div class="services-dots">
                            {(0..total)
                                .map(|idx| {
                                    let aria = format!("Go to slide {}", idx + 1);
                                    view! {
                                        <button
                                            type="button"
                                            class="services-dot"
                                            class:is-active=move || current.get() == idx
                                            aria-label=aria
                                            on:click=move |_| set_current.set(idx)
                                        ></button>
                                    }
                                })
                                .collect_view()}
                        </div>
                        <button type="button" class="services-nav-arrow" data-carousel-next="" aria-label="Next service" on:click=next>
                            "→"
                        </button>
                    </div>
                </div>
            </div>
        </section>
    }
}
