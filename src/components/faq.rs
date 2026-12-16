use leptos::prelude::*;

use crate::data::portfolio::FAQS;

#[cfg(not(feature = "ssr"))]
use crate::utils::scroll::scroll_to_selector;

#[component]
pub fn FaqSection() -> impl IntoView {
    let (open_idx, set_open_idx) = signal(Some(0usize));

    let jump_contact = move |ev: web_sys::MouseEvent| {
        #[cfg(not(feature = "ssr"))]
        {
            ev.prevent_default();
            scroll_to_selector("#contact");
        }
        #[cfg(feature = "ssr")]
        let _ = ev;
    };

    view! {
        <section
            id="faq"
            class="w-full relative z-30 bg-[#FAF9F6] text-[#202522] py-24 md:py-32 px-6 md:px-16 lg:px-24 border-t border-[#DADDD7] overflow-hidden"
        >
            <img
                src="/public/images/faq-bg.jpg"
                alt=""
                aria-hidden="true"
                loading="lazy"
                decoding="async"
                class="absolute inset-0 w-full h-full object-cover blur-[1.5px] scale-[1.01] z-0 pointer-events-none"
            />
            <div class="absolute inset-0 bg-[#FAF9F6]/75 z-0 pointer-events-none"></div>

            <div class="max-w-6xl mx-auto relative z-10">
                <div class="reveal mb-14 text-center max-w-2xl mx-auto">
                    <span class="inline-flex items-center gap-2 font-mono text-xs font-bold uppercase tracking-[0.25em] text-[#176B5B] mb-3">
                        <span>">"</span>
                        <span>"Frequently Asked Questions"</span>
                    </span>
                    <h2 class="font-sans font-black text-3xl sm:text-4xl md:text-5xl tracking-tight leading-tight text-[#202522]">
                        "Everything You Need to Know."
                    </h2>
                </div>

                <div class="grid grid-cols-1 lg:grid-cols-12 gap-10 md:gap-14 items-start">
                    <div class="lg:col-span-5 lg:sticky lg:top-28 relative overflow-hidden rounded-[28px] bg-[#202522] shadow-xl h-[400px] sm:h-[440px] p-6 sm:p-8 flex flex-col justify-end">
                        <img src="/public/images/faq-bg.jpg" alt="Studio Workspace" class="absolute inset-0 w-full h-full object-cover z-0" loading="lazy" />
                        <div class="absolute inset-0 bg-gradient-to-t from-black/90 via-black/40 to-transparent z-10 pointer-events-none"></div>

                        <div class="relative z-20 space-y-3">
                            <h3 class="font-sans font-black text-2xl sm:text-3xl text-white tracking-tight leading-snug">
                                "Have a project in mind?"
                            </h3>
                            <p class="font-sans text-xs sm:text-sm text-white/80 leading-relaxed font-normal">
                                "Let's discuss your ideas, scope, and timeline to build something distinctive together."
                            </p>
                            <a
                                href="#contact"
                                class="inline-flex items-center gap-2 px-5 py-2.5 rounded-full bg-[#176B5B] hover:bg-[#105044] text-white text-xs font-mono font-bold tracking-wider uppercase transition-colors shadow-sm"
                                on:click=jump_contact
                            >
                                <span>"Get in Touch"</span>
                                <span>"↗"</span>
                            </a>
                        </div>
                    </div>

                    <div class="lg:col-span-7 flex flex-col bg-[#FAF9F6]/95 border border-[#DADDD7] rounded-3xl px-6 sm:px-8 py-2 shadow-sm">
                        {FAQS
                            .iter()
                            .enumerate()
                            .map(|(idx, faq)| {
                                let is_open = move || open_idx.get() == Some(idx);
                                view! {
                                    <div class="faq-accordion-item" class:is-open=is_open>
                                        <button
                                            type="button"
                                            class="faq-question-btn"
                                            aria-expanded=move || if is_open() { "true" } else { "false" }
                                            on:click=move |_| {
                                                set_open_idx.update(|cur| {
                                                    *cur = if *cur == Some(idx) { None } else { Some(idx) };
                                                });
                                            }
                                        >
                                            <span class="faq-question-text font-sans font-bold text-base sm:text-lg text-[#202522] tracking-tight">
                                                {faq.question}
                                            </span>
                                            <span class="faq-toggle-icon">"+"</span>
                                        </button>
                                        <div class="faq-answer-panel">
                                            <p class="font-sans text-xs sm:text-sm text-[#595F5B] leading-relaxed mb-3">
                                                {faq.intro}
                                            </p>
                                            <ul class="space-y-2 font-sans text-xs sm:text-sm text-[#595F5B]">
                                                {faq.bullets
                                                    .iter()
                                                    .map(|&(lead, tail)| {
                                                        view! {
                                                            <li class="flex items-start gap-2.5">
                                                                <span class="text-[#176B5B] font-bold mt-0.5">"•"</span>
                                                                <span>
                                                                    <strong class="text-[#202522]">{lead}</strong>
                                                                    {" "}
                                                                    {tail}
                                                                </span>
                                                            </li>
                                                        }
                                                    })
                                                    .collect_view()}
                                            </ul>
                                        </div>
                                    </div>
                                }
                            })
                            .collect_view()}
                    </div>
                </div>
            </div>
        </section>
    }
}
