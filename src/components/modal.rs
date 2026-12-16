use leptos::prelude::*;

use crate::data::portfolio::find_case_study;

#[component]
pub fn CaseStudyModal(
    active_key: ReadSignal<Option<&'static str>>,
    on_close: Callback<()>,
) -> impl IntoView {
    let study = move || active_key.get().and_then(find_case_study);

    view! {
        <div
            id="project-modal"
            class="fixed inset-0 z-[300] items-center justify-center p-4 bg-black/60 backdrop-blur-xl"
            class:hidden=move || study().is_none()
            class:flex=move || study().is_some()
            role="dialog"
            aria-modal="true"
            aria-labelledby="modal-title"
            on:click=move |ev| {
                if let Some(target) = ev.target() {
                    if let Some(current) = ev.current_target() {
                        if target == current {
                            on_close.run(());
                        }
                    }
                }
            }
        >
            {move || {
                study().map(|data| {
                    view! {
                        <div class="relative w-full max-w-2xl rounded-3xl border border-[#DADDD7] bg-[#FAF9F6] p-6 sm:p-10 shadow-2xl space-y-6 text-[#202522] max-h-[90vh] overflow-y-auto">
                            <button
                                id="modal-close-btn"
                                type="button"
                                aria-label="Close modal"
                                class="absolute top-6 right-6 p-2 rounded-full border border-[#DADDD7] bg-[#F0EFEB] hover:bg-[#DADDD7] text-[#595F5B] hover:text-[#202522] transition-all"
                                on:click=move |_| on_close.run(())
                            >
                                <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                                    <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12" />
                                </svg>
                            </button>

                            <div class="flex items-center gap-3 text-xs font-mono text-[#595F5B]">
                                <span
                                    id="modal-badge"
                                    class="px-2.5 py-0.5 rounded-full bg-[#F0EFEB] text-[#176B5B] font-semibold border border-[#DADDD7]"
                                >
                                    {data.badge}
                                </span>
                                <span id="modal-date" class="text-[#595F5B]">{data.date}</span>
                            </div>

                            <div>
                                <h3 id="modal-title" class="text-2xl sm:text-3xl font-black text-[#202522] tracking-tight">
                                    {data.title}
                                </h3>
                                <p id="modal-subtitle" class="text-sm font-mono text-[#595F5B] mt-1">
                                    {data.subtitle}
                                </p>
                            </div>

                            <div
                                id="modal-body"
                                class="space-y-4 text-sm text-[#595F5B] leading-relaxed border-t border-b border-[#DADDD7] py-5"
                            >
                                <p>
                                    <strong>"Overview: "</strong>
                                    {data.overview}
                                </p>
                                <p class="pt-2">
                                    <strong>{data.section_a_heading}</strong>
                                </p>
                                <ul class="list-disc pl-5 space-y-1.5 text-[#595F5B]">
                                    {data.section_a_items
                                        .iter()
                                        .map(|&item| view! { <li>{item}</li> })
                                        .collect_view()}
                                </ul>
                                <p class="pt-2">
                                    <strong>{data.section_b_heading}</strong>
                                </p>
                                <ul class="list-disc pl-5 space-y-1.5 text-[#595F5B]">
                                    {data.section_b_items
                                        .iter()
                                        .map(|&item| view! { <li>{item}</li> })
                                        .collect_view()}
                                </ul>
                            </div>

                            <div>
                                <div class="text-[11px] font-mono text-[#595F5B] uppercase tracking-wider mb-2">
                                    "Technologies & Architecture"
                                </div>
                                <div id="modal-chips" class="flex flex-wrap gap-1.5">
                                    {data.chips
                                        .iter()
                                        .map(|&chip| {
                                            view! {
                                                <span class="px-2.5 py-1 rounded-full text-xs font-mono bg-[#F0EFEB] text-[#202522] border border-[#DADDD7]">
                                                    {chip}
                                                </span>
                                            }
                                        })
                                        .collect_view()}
                                </div>
                            </div>

                            <div class="flex items-center justify-between pt-2">
                                <a
                                    id="modal-link-btn"
                                    href=data.link
                                    target="_blank"
                                    rel="noopener noreferrer"
                                    class="inline-flex items-center gap-2 px-5 py-2.5 rounded-full bg-[#176B5B] text-white font-semibold text-xs hover:bg-[#105044] transition-all shadow-sm"
                                >
                                    <span>{data.link_text}</span>
                                </a>
                                <button
                                    id="modal-dismiss-btn"
                                    type="button"
                                    class="text-xs font-mono text-[#595F5B] hover:text-[#202522] transition-colors"
                                    on:click=move |_| on_close.run(())
                                >
                                    "Close Window [ESC]"
                                </button>
                            </div>
                        </div>
                    }
                })
            }}
        </div>
    }
}

#[component]
pub fn ToastBanner(message: ReadSignal<Option<String>>) -> impl IntoView {
    view! {
        <div
            id="toast"
            class="bg-[#202522] border border-[#DADDD7] text-[#FAF9F6] text-xs font-mono px-4 py-2.5 rounded-full shadow-2xl flex items-center gap-2"
            class:show=move || message.get().is_some()
            role="status"
            aria-live="polite"
        >
            <span class="w-2 h-2 rounded-full bg-[#176B5B]"></span>
            <span id="toast-text">{move || message.get().unwrap_or_default()}</span>
        </div>
    }
}
