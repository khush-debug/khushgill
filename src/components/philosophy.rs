use leptos::prelude::*;

use crate::data::portfolio::PROCESS_STEPS;

#[cfg(not(feature = "ssr"))]
use crate::utils::scroll::scroll_to_selector;

#[component]
pub fn PhilosophySection() -> impl IntoView {
    let jump = move |ev: web_sys::MouseEvent, sel: &'static str| {
        #[cfg(not(feature = "ssr"))]
        {
            ev.prevent_default();
            scroll_to_selector(sel);
        }
        #[cfg(feature = "ssr")]
        let _ = (ev, sel);
    };

    view! {
        <section
            id="philosophy"
            class="w-full relative z-30 teal-ambient-bg text-[#FAF9F6] py-20 md:py-28 px-6 md:px-16 lg:px-24 border-t border-white/10"
        >
            <div class="max-w-6xl mx-auto">
                <div class="reveal mb-10 max-w-2xl">
                    <span class="inline-flex items-center gap-3 font-mono text-[11px] sm:text-xs font-semibold uppercase tracking-[0.2em] text-[#2AA88F] mb-3">
                        <span class="w-6 h-[1.5px] bg-[#2AA88F] shrink-0" aria-hidden="true"></span>
                        <span>"Why Work With Me"</span>
                    </span>
                    <h2 class="font-serif font-medium text-4xl sm:text-5xl md:text-[54px] tracking-tight leading-[1.06]">
                        <span class="text-[#FAF9F6] block">"Thoughtful Design."</span>
                        <span class="text-[#2AA88F] block">"Reliable Projects."</span>
                    </h2>
                    <p class="font-sans text-xs sm:text-sm md:text-[15px] text-[#DADDD7]/80 leading-relaxed mt-3.5 max-w-lg font-normal">
                        "From the first conversation to the final delivery, I keep your goals in focus and make each step easy to follow."
                    </p>
                </div>

                <div class="grid grid-cols-1 lg:grid-cols-12 gap-5 sm:gap-6 items-stretch">
                    <div class="lg:col-span-7 bg-[#FAF9F6] border border-[#176B5B]/70 rounded-2xl p-7 sm:p-10 flex flex-col justify-center shadow-xs">
                        <h3 class="font-sans font-bold text-lg sm:text-xl text-[#202522] tracking-tight mb-2">
                            "Designed around your goals"
                        </h3>
                        <p class="font-sans text-xs sm:text-sm text-[#595F5B] leading-relaxed mb-6 font-normal max-w-md">
                            "Every project starts with understanding your business, your audience, and what you want to achieve."
                        </p>
                        <ul class="space-y-3 font-sans text-xs sm:text-sm text-[#202522]/85">
                            {[
                                "Design that reflects your brand.",
                                "Practical choices explained simply.",
                                "Consistency across websites, graphics, and branding.",
                                "Work reviewed and refined before delivery.",
                            ]
                                .iter()
                                .map(|&line| {
                                    view! {
                                        <li class="flex items-center gap-3">
                                            <svg class="w-3.5 h-3.5 text-[#176B5B] shrink-0" fill="none" stroke="currentColor" stroke-width="2" viewBox="0 0 24 24" aria-hidden="true">
                                                <path stroke-linecap="round" stroke-linejoin="round" d="M4.5 12.75l6 6 9-13.5" />
                                            </svg>
                                            <span>{line}</span>
                                        </li>
                                    }
                                })
                                .collect_view()}
                        </ul>
                    </div>

                    <div class="lg:col-span-5 flex flex-col gap-5 sm:gap-6">
                        <div class="bg-[#FAF9F6] border border-[#DADDD7]/80 rounded-2xl p-6 sm:p-7 flex flex-col justify-between shadow-xs hover:border-[#176B5B]/50 transition-colors">
                            <h4 class="font-sans font-bold text-base sm:text-lg text-[#202522] tracking-tight mb-1">
                                "One point of contact"
                            </h4>
                            <p class="font-sans text-xs sm:text-sm text-[#595F5B] leading-relaxed mb-3.5 font-normal">
                                "Work directly with me throughout your project."
                            </p>
                            <ul class="space-y-2 font-sans text-xs sm:text-sm text-[#202522]/85">
                                {["Clear scope and agreed timelines.", "Regular progress updates.", "Feedback at each stage."]
                                    .iter()
                                    .map(|&line| {
                                        view! {
                                            <li class="flex items-center gap-2.5">
                                                <span class="w-1 h-1 rounded-full bg-[#202522] shrink-0"></span>
                                                <span>{line}</span>
                                            </li>
                                        }
                                    })
                                    .collect_view()}
                            </ul>
                        </div>

                        <div class="bg-[#161A18] text-[#FAF9F6] border border-white/15 rounded-2xl p-6 sm:p-7 flex flex-col justify-between shadow-md">
                            <div>
                                <h4 class="font-sans font-bold text-base sm:text-lg text-white tracking-tight mb-3">
                                    "Care through completion"
                                </h4>
                                <ul class="space-y-2 font-sans text-xs sm:text-sm text-[#DADDD7]/90 mb-5">
                                    {["Files prepared and ready to use.", "Websites checked across screen sizes.", "A clear handover at completion."]
                                        .iter()
                                        .map(|&line| {
                                            view! {
                                                <li class="flex items-center gap-2.5">
                                                    <span class="w-1 h-1 rounded-full bg-[#FAF9F6] shrink-0"></span>
                                                    <span>{line}</span>
                                                </li>
                                            }
                                        })
                                        .collect_view()}
                                </ul>
                            </div>
                            <a
                                href="#contact"
                                class="inline-flex items-center justify-center gap-2 w-full px-5 py-2.5 rounded-lg bg-[#176B5B] hover:bg-[#105044] text-white text-xs sm:text-sm font-sans font-medium transition-colors shadow-xs"
                                on:click=move |ev| jump(ev, "#contact")
                            >
                                <span>"Let's discuss your project"</span>
                                <span>"↗"</span>
                            </a>
                        </div>
                    </div>
                </div>

                <div class="mt-10 sm:mt-12 pt-2">
                    <a
                        href="#process-stack"
                        class="group block focus:outline-none"
                        aria-label="Scroll to 5-step interactive deck: Understand, Plan, Create, Review, Deliver"
                        on:click=move |ev| jump(ev, "#process-stack")
                    >
                        <div class="relative grid grid-cols-5 items-start">
                            <div class="absolute top-[6px] left-[10%] right-[10%] h-[1px] bg-white/20 z-0" aria-hidden="true"></div>
                            {PROCESS_STEPS
                                .iter()
                                .map(|step| {
                                    view! {
                                        <div class="relative z-10 flex flex-col items-center gap-2.5 text-center">
                                            <span class="w-3 h-3 rounded-full border-[1.5px] border-[#2AA88F] bg-[#202522] group-hover:bg-[#2AA88F] transition-colors"></span>
                                            <span class="font-sans text-[11px] sm:text-xs font-semibold text-[#FAF9F6] group-hover:text-[#2AA88F] transition-colors">
                                                {step.title}
                                            </span>
                                        </div>
                                    }
                                })
                                .collect_view()}
                        </div>
                    </a>
                </div>
            </div>
        </section>
    }
}
