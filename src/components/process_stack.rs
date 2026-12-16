use leptos::prelude::*;

use crate::data::portfolio::PROCESS_STEPS;

#[component]
pub fn ProcessStackSection() -> impl IntoView {
    view! {
        <section id="process-stack" class="relative z-30 bg-[#202522] text-white font-grotesk" style="height: calc(5 * 100svh);">
            <div
                id="step-stack-panel"
                class="sticky top-0 h-svh overflow-hidden"
                style="--tint: #176B5B; --tint-ink: #ffffff; --radius: 24px; --p: 0;"
            >
                <div class="absolute inset-0 bg-[#202522]"></div>
                <div class="absolute inset-x-[-20%] bottom-0 h-[70svh] bg-[radial-gradient(50%_60%_at_50%_100%,rgba(23,107,91,0.48),rgba(23,107,91,0.14)_50%,transparent_80%)] pointer-events-none"></div>

                <div aria-hidden="true" class="pointer-events-none absolute inset-x-0 top-1/2 -translate-y-1/2 overflow-hidden">
                    <div
                        data-band=""
                        class="flex w-max whitespace-nowrap will-change-transform text-[clamp(5rem,13vw,13rem)] leading-none font-light tracking-[-0.045em] text-white/90"
                    >
                        <span data-unit="" class="flex items-center">
                            "How It Works"
                            <span class="mx-[0.35em] inline-block h-[0.16em] w-[0.16em] rounded-full bg-[var(--tint)]"></span>
                        </span>
                        {[(); 4]
                            .iter()
                            .map(|_| {
                                view! {
                                    <span class="flex items-center">
                                        "How It Works"
                                        <span class="mx-[0.35em] inline-block h-[0.16em] w-[0.16em] rounded-full bg-[var(--tint)]"></span>
                                    </span>
                                }
                            })
                            .collect_view()}
                    </div>
                </div>

                <div data-deck="" class="pointer-events-none absolute top-1/2 left-1/2 h-0 w-0" style="perspective-origin: 0 0;" aria-hidden="true"></div>

                <ol class="sr-only">
                    {PROCESS_STEPS
                        .iter()
                        .enumerate()
                        .map(|(idx, step)| {
                            let text = format!("Step {} of 5: {}. {}", idx + 1, step.title, step.line);
                            view! { <li>{text}</li> }
                        })
                        .collect_view()}
                </ol>
            </div>
        </section>
    }
}
