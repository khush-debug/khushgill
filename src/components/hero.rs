use leptos::prelude::*;

use crate::data::portfolio::HERO_PROJECTS;

#[cfg(not(feature = "ssr"))]
use crate::utils::scroll::scroll_to_selector;

#[component]
pub fn HeroSection() -> impl IntoView {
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
        <section id="hero" class="relative teal-ambient-bg text-[#FAF9F6] pb-14 md:pb-20 overflow-hidden">
            <div class="w-full relative z-10">
                <div class="w-full aspect-video md:aspect-auto md:h-[calc(100svh-68px)] overflow-hidden bg-[#FAF9F6]">
                    <img
                        src="/public/images/hero-banner.jpg"
                        alt="Khushman Gill — Graphic Designer & UI/UX Designer"
                        width="1920"
                        height="1081"
                        class="w-full h-full object-cover object-center block"
                        loading="eager"
                        fetchpriority="high"
                    />
                </div>

                <div class="w-full px-6 md:px-10 lg:px-12">
                    <div class="stomp-group" data-stomp-group="">
                        <div class="mt-8 md:mt-10 flex flex-col xl:flex-row xl:items-center justify-between gap-6 lg:gap-6 xl:gap-8">
                            <div class="shrink-0">
                                <h1 class="font-serif font-medium text-3xl sm:text-4xl md:text-4xl lg:text-[42px] xl:text-[46px] leading-[1.08] tracking-[-0.02em] text-[#FAF9F6]">
                                    <span class="stomp-item stomp-word" style="--stomp-delay: 0ms;">"Websites,"</span>
                                    " "
                                    <span class="stomp-item stomp-word italic text-[#2AA88F] font-normal" style="--stomp-delay: 110ms;">
                                        "graphics"
                                    </span>
                                    " "
                                    <span class="stomp-item stomp-word" style="--stomp-delay: 220ms;">"& identities."</span>
                                </h1>
                            </div>

                            <div class="hidden xl:block w-[1px] h-10 bg-white/15 shrink-0"></div>

                            <p
                                class="stomp-item font-sans text-xs sm:text-sm md:text-base text-[#DADDD7]/80 leading-relaxed max-w-xs md:max-w-sm font-normal"
                                style="--stomp-delay: 340ms;"
                            >
                                "Design and frontend development for businesses and creators."
                            </p>

                            <div class="stomp-item flex items-center gap-3 shrink-0" style="--stomp-delay: 420ms;">
                                <a
                                    href="#work"
                                    class="inline-flex items-center gap-1.5 px-4 sm:px-5 py-2.5 rounded-lg bg-[#176B5B] hover:bg-[#105044] text-white font-sans font-medium text-xs sm:text-sm transition-all shadow-xs"
                                    on:click=move |ev| jump(ev, "#work")
                                >
                                    <span>"View my work"</span>
                                    <span>"↗"</span>
                                </a>
                                <a
                                    href="#contact"
                                    class="inline-flex items-center px-4 sm:px-5 py-2.5 rounded-lg border border-[#FAF9F6]/30 hover:border-[#FAF9F6] hover:bg-white/10 text-[#FAF9F6] font-sans font-medium text-xs sm:text-sm transition-all"
                                    on:click=move |ev| jump(ev, "#contact")
                                >
                                    <span>"Start a project"</span>
                                </a>
                            </div>
                        </div>

                        <div class="mt-8 md:mt-10 border-y border-white/15 grid grid-cols-2 lg:grid-cols-4 divide-y lg:divide-y-0 lg:divide-x divide-white/15">
                            <div class="stomp-item py-4 px-4 flex items-center justify-center gap-2.5 text-[#FAF9F6]" style="--stomp-delay: 500ms;">
                                <svg class="w-4 h-4 text-[#2AA88F] shrink-0" fill="none" stroke="currentColor" stroke-width="1.8" viewBox="0 0 24 24" aria-hidden="true">
                                    <rect x="2" y="3" width="20" height="14" rx="2" />
                                    <path d="M8 21h8M12 17v4" />
                                </svg>
                                <span class="font-sans text-xs sm:text-sm font-medium">"Website Design"</span>
                            </div>

                            <div class="stomp-item py-4 px-4 flex items-center justify-center gap-2.5 text-[#FAF9F6]" style="--stomp-delay: 580ms;">
                                <svg class="w-4 h-4 text-[#2AA88F] shrink-0" fill="none" stroke="currentColor" stroke-width="1.8" viewBox="0 0 24 24" aria-hidden="true">
                                    <path stroke-linecap="round" stroke-linejoin="round" d="M16 18l6-6-6-6M8 6l-6 6 6 6M14.5 4l-5 16" />
                                </svg>
                                <span class="font-sans text-xs sm:text-sm font-medium">"Web Development"</span>
                            </div>

                            <div class="stomp-item py-4 px-4 flex items-center justify-center gap-2.5 text-[#FAF9F6]" style="--stomp-delay: 660ms;">
                                <svg class="w-4 h-4 text-[#2AA88F] shrink-0" fill="none" stroke="currentColor" stroke-width="1.8" viewBox="0 0 24 24" aria-hidden="true">
                                    <path stroke-linecap="round" stroke-linejoin="round" d="M12 19l7-7 3 3-7 7-3-3z" />
                                    <path stroke-linecap="round" stroke-linejoin="round" d="M18 13l-1.5-7.5L2 2l3.5 14.5L13 18l5-5z" />
                                </svg>
                                <span class="font-sans text-xs sm:text-sm font-medium">"Graphic Design"</span>
                            </div>

                            <div class="stomp-item py-4 px-4 flex items-center justify-center gap-2.5 text-[#FAF9F6]" style="--stomp-delay: 740ms;">
                                <svg class="w-4 h-4 text-[#2AA88F] shrink-0" fill="none" stroke="currentColor" stroke-width="1.8" viewBox="0 0 24 24" aria-hidden="true">
                                    <path stroke-linecap="round" stroke-linejoin="round" d="M12 2L2 7l10 5 10-5-10-5zM2 17l10 5 10-5M2 12l10 5 10-5" />
                                </svg>
                                <span class="font-sans text-xs sm:text-sm font-medium">"Brand Identity"</span>
                            </div>
                        </div>
                    </div>

                    <div class="mt-10 md:mt-12">
                        <div class="stomp-group flex items-baseline justify-between mb-5" data-stomp-group="">
                            <h2
                                class="stomp-item font-serif font-medium text-2xl sm:text-3xl text-[#FAF9F6] tracking-tight"
                                style="--stomp-delay: 0ms;"
                            >
                                "Projects"
                            </h2>
                            <a
                                href="#work"
                                class="stomp-item inline-flex items-center gap-1.5 font-sans text-xs sm:text-sm font-medium text-[#2AA88F] hover:text-[#FAF9F6] transition-colors group"
                                style="--stomp-delay: 120ms;"
                                on:click=move |ev| jump(ev, "#work")
                            >
                                <span>"Explore projects"</span>
                                <span class="transition-transform group-hover:translate-x-0.5 group-hover:-translate-y-0.5">"↗"</span>
                            </a>
                        </div>

                        <div class="flex flex-col gap-12 md:gap-16">
                            {HERO_PROJECTS
                                .iter()
                                .map(|proj| {
                                    let stage_cls = if proj.dark_stage {
                                        "macbook-stage relative w-full aspect-[2.05/1] rounded-[20px] sm:rounded-[28px] md:rounded-[32px] overflow-hidden border border-[#202522]/20 bg-[#0d0e10] shadow-sm"
                                    } else {
                                        "macbook-stage relative w-full aspect-[2.05/1] rounded-[20px] sm:rounded-[28px] md:rounded-[32px] overflow-hidden border border-[#DADDD7] bg-[#E9EAED] shadow-xs"
                                    };
                                    let loading = if proj.eager { "eager" } else { "lazy" };
                                    view! {
                                        <a
                                            href=proj.url
                                            target="_blank"
                                            rel="noopener noreferrer"
                                            class="macbook-card group block w-full"
                                            data-macbook-card=""
                                            data-tilt-dir=proj.tilt_dir.to_string()
                                        >
                                            <div class=stage_cls>
                                                <div class="macbook-motion-layer w-full h-full relative" data-macbook-target="">
                                                    <img
                                                        src=proj.image_src
                                                        alt=proj.image_alt
                                                        class="w-full h-full object-cover block select-none"
                                                        loading=loading
                                                        decoding="async"
                                                    />
                                                    <div class="macbook-glare"></div>
                                                </div>

                                                <div class="macbook-cta-pill absolute bottom-4 right-4 sm:bottom-6 sm:right-6 z-20 inline-flex items-center gap-3 pl-5 pr-2 py-2 rounded-full bg-[#176B5B] text-white border border-white/25 shadow-lg opacity-100 md:opacity-0 md:translate-y-2 md:group-hover:opacity-100 md:group-hover:translate-y-0">
                                                    <span class="font-sans text-xs sm:text-sm font-medium tracking-tight">"View Project"</span>
                                                    <span class="macbook-cta-arrow w-7 h-7 sm:w-8 sm:h-8 rounded-full bg-[#202522] text-white flex items-center justify-center text-xs">
                                                        "→"
                                                    </span>
                                                </div>
                                            </div>

                                            <div class="mt-4 sm:mt-5 px-1">
                                                <p class="font-sans text-xs sm:text-sm text-[#DADDD7]/75">{proj.subtitle}</p>
                                                <h3 class="font-sans font-bold text-lg sm:text-xl text-[#FAF9F6] group-hover:text-[#2AA88F] transition-colors mt-0.5 flex items-center gap-2 flex-wrap">
                                                    <span>
                                                        {proj.title}
                                                        {proj.progress_tag.map(|tag| {
                                                            view! {
                                                                <span class="font-medium text-[#DADDD7]/70 text-base">
                                                                    {" "}
                                                                    {tag}
                                                                </span>
                                                            }
                                                        })}
                                                    </span>
                                                    <span class="text-sm opacity-60 group-hover:opacity-100 group-hover:translate-x-0.5 transition-all">
                                                        "↗"
                                                    </span>
                                                </h3>
                                            </div>
                                        </a>
                                    }
                                })
                                .collect_view()}
                        </div>
                    </div>
                </div>
            </div>
        </section>
    }
}
