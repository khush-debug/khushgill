use leptos::prelude::*;

use crate::data::portfolio::NAV_LINKS;

#[cfg(not(feature = "ssr"))]
use crate::utils::scroll::{scroll_to_selector, set_body_overflow};

#[component]
pub fn SiteHeader(menu_open: ReadSignal<bool>, set_menu_open: WriteSignal<bool>) -> impl IntoView {
    let toggle_menu = move |_| {
        let next = !menu_open.get_untracked();
        set_menu_open.set(next);
        #[cfg(not(feature = "ssr"))]
        set_body_overflow(next);
    };

    let navigate = move |ev: web_sys::MouseEvent, href: &'static str| {
        #[cfg(not(feature = "ssr"))]
        {
            ev.prevent_default();
            scroll_to_selector(href);
        }
        #[cfg(feature = "ssr")]
        let _ = (ev, href);
    };

    view! {
        <header class="sticky top-0 left-0 w-full z-50 bg-[#FAF9F6]/95 backdrop-blur-md border-b border-[#DADDD7]/60 px-6 md:px-10 lg:px-12 py-4">
            <div class="w-full flex items-center justify-between gap-6">
                <a
                    href="#hero"
                    class="flex items-center group select-none"
                    on:click=move |ev| navigate(ev, "#hero")
                >
                    <span class="font-serif font-medium text-xl md:text-2xl tracking-tight text-[#202522] group-hover:text-[#176B5B] transition-colors">
                        "Khushman Gill"
                    </span>
                </a>

                <nav
                    class="hidden md:flex items-center gap-8 text-sm font-sans font-medium text-[#595F5B]"
                    aria-label="Primary Navigation"
                >
                    {NAV_LINKS
                        .iter()
                        .map(|item| {
                            let href = item.href;
                            view! {
                                <a
                                    href=href
                                    class="hover:text-[#176B5B] transition-colors"
                                    on:click=move |ev| navigate(ev, href)
                                >
                                    {item.label}
                                </a>
                            }
                        })
                        .collect_view()}
                </nav>

                <div class="flex items-center gap-3">
                    <a
                        href="#contact"
                        class="inline-flex items-center gap-1.5 px-4 sm:px-5 py-2 rounded-lg bg-[#176B5B] hover:bg-[#105044] text-white font-sans font-medium text-xs sm:text-sm transition-all shadow-xs"
                        on:click=move |ev| navigate(ev, "#contact")
                    >
                        <span>"Let's talk"</span>
                        <span>"↗"</span>
                    </a>

                    <button
                        id="menu-toggle"
                        type="button"
                        class="menu-toggle-btn md:hidden !w-10 !h-10"
                        class:is-active=move || menu_open.get()
                        aria-label=move || if menu_open.get() { "Close menu" } else { "Open menu" }
                        aria-expanded=move || if menu_open.get() { "true" } else { "false" }
                        on:click=toggle_menu
                    >
                        <span class="menu-bar-top"></span>
                        <span class="menu-bar-mid"></span>
                        <span class="menu-bar-bot"></span>
                    </button>
                </div>
            </div>
        </header>
    }
}

#[component]
pub fn FullscreenMenu(
    menu_open: ReadSignal<bool>,
    set_menu_open: WriteSignal<bool>,
    on_copy_email: Callback<()>,
) -> impl IntoView {
    let close = move || {
        set_menu_open.set(false);
        #[cfg(not(feature = "ssr"))]
        set_body_overflow(false);
    };

    let navigate = move |ev: web_sys::MouseEvent, href: &'static str| {
        close();
        #[cfg(not(feature = "ssr"))]
        {
            ev.prevent_default();
            scroll_to_selector(href);
        }
        #[cfg(feature = "ssr")]
        let _ = (ev, href);
    };

    let items: &[(&str, &str, &str)] = &[
        ("#about", "01", "Services"),
        ("#work", "02", "Selected Works"),
        ("#philosophy", "03", "My approach"),
        ("#faq", "04", "FAQs"),
        ("#contact", "05", "Contact"),
    ];

    view! {
        <div id="fullscreen-menu" class:open=move || menu_open.get() aria-hidden=move || if menu_open.get() { "false" } else { "true" }>
            <div class="flex items-center justify-between pb-6 border-b border-[#FAF9F6]/15">
                <div class="flex flex-col">
                    <span class="font-sans font-black text-2xl tracking-tighter text-[#FAF9F6]">
                        "Khushman Singh Gill"
                    </span>
                    <span class="text-xs font-mono text-[#FAF9F6]/60 uppercase tracking-widest mt-0.5">
                        "Frontend Developer · UI/UX Designer · Brand Strategist · Graphic Designer"
                    </span>
                </div>
                <button
                    id="menu-close"
                    type="button"
                    class="px-5 py-2 rounded-full border border-[#FAF9F6]/20 hover:bg-[#176B5B] hover:border-[#176B5B] hover:text-white text-[#FAF9F6] text-xs font-mono font-bold tracking-widest uppercase transition-all"
                    on:click=move |_| close()
                >
                    "Close [✕]"
                </button>
            </div>

            <div class="flex flex-col my-auto py-8">
                {items
                    .iter()
                    .map(|&(href, num, label)| {
                        view! {
                            <a
                                href=href
                                class="menu-link-item group"
                                on:click=move |ev| navigate(ev, href)
                            >
                                <span class="text-xs font-mono text-[#176B5B] tracking-widest font-bold shrink-0">
                                    {num}
                                </span>
                                <span class="menu-link-name">{label}</span>
                                <span class="text-xs font-mono text-[#FAF9F6]/50 group-hover:text-[#176B5B] group-hover:translate-x-2 transition-transform shrink-0">
                                    "↗"
                                </span>
                            </a>
                        }
                    })
                    .collect_view()}
            </div>

            <div class="flex flex-col sm:flex-row sm:items-center justify-between pt-6 border-t border-[#FAF9F6]/15 text-xs font-mono text-[#FAF9F6]/60 gap-4">
                <div class="flex items-center gap-6">
                    <a
                        href="https://instagram.com/kggills"
                        target="_blank"
                        rel="noopener noreferrer"
                        class="hover:text-[#176B5B] underline transition-colors"
                    >
                        "Instagram @kggills ↗"
                    </a>
                    <a
                        href="https://github.com/khush-debug"
                        target="_blank"
                        rel="noopener noreferrer"
                        class="hover:text-[#176B5B] underline transition-colors"
                    >
                        "GitHub @khush-debug ↗"
                    </a>
                    <button
                        type="button"
                        data-copy-email
                        class="hover:text-[#176B5B] underline transition-colors text-left"
                        on:click=move |_| on_copy_email.run(())
                    >
                        "Copy Email ↗"
                    </button>
                </div>
                <div>"Punjab, India • Global Scope"</div>
            </div>
        </div>
    }
}
