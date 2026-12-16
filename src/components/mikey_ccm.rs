use leptos::prelude::*;

#[component]
pub fn MikeyCcmShowcase() -> impl IntoView {
    view! {
        <section
            id="mikey-ccm"
            aria-label="Mikey CCM Creator Portfolio"
            class="w-full relative teal-ambient-bg text-[#FAF9F6] pt-4 pb-20 md:pb-28 px-6 md:px-10 lg:px-12"
        >
            <div class="max-w-[1440px] mx-auto">
                <article class="reveal rounded-[24px] md:rounded-[28px] bg-[#FAF9F6] text-[#202522] border border-[#DADDD7] shadow-[0_24px_60px_-20px_rgba(0,0,0,0.45)] p-6 sm:p-8 lg:p-10">
                    <div class="flex flex-col md:flex-row md:items-start justify-between gap-5 mb-7 md:mb-8">
                        <div class="min-w-0">
                            <span class="block font-mono text-[11px] sm:text-xs font-bold uppercase tracking-[0.2em] text-[#176B5B]">
                                "02 / Creator Portfolio"
                            </span>
                            <h2 class="font-grotesk font-extrabold text-3xl sm:text-4xl lg:text-[44px] leading-[1.06] tracking-[-0.03em] text-[#202522] mt-1.5">
                                "Mikey CCM"
                            </h2>
                            <p class="font-sans text-sm sm:text-base text-[#595F5B] mt-2 max-w-2xl leading-relaxed">
                                "A portfolio for a Roblox creator manager, featuring a filterable game roster and direct Discord contact."
                            </p>
                        </div>

                        <a
                            href="https://mikeyccm.vercel.app/"
                            target="_blank"
                            rel="noopener noreferrer"
                            class="inline-flex items-center gap-2 shrink-0 self-start rounded-xl bg-[#176B5B] hover:bg-[#105044] text-white px-5 py-3 font-sans text-sm font-semibold tracking-tight transition-all duration-200 hover:-translate-y-0.5 shadow-sm"
                        >
                            <span>"Open Live Website"</span>
                            <span aria-hidden="true">"↗"</span>
                        </a>
                    </div>

                    <div class="grid grid-cols-1 sm:grid-cols-2 xl:grid-cols-4 gap-5">
                        <a href="https://mikeyccm.vercel.app/" target="_blank" rel="noopener noreferrer" class="group block focus:outline-none">
                            <div class="relative aspect-[16/10] rounded-xl overflow-hidden bg-[#0b0b0d] border border-[#DADDD7]/80 shadow-xs transition-transform duration-300 group-hover:-translate-y-1 flex flex-col justify-between p-3.5 text-[#f5f4ef] select-none">
                                <div class="flex items-center justify-between text-[7px] font-sans border-b border-white/10 pb-1.5">
                                    <span class="font-extrabold tracking-tight text-[9px]">
                                        "Mikey"
                                        <em class="not-italic text-[#eb5146] ml-0.5 text-[7px] uppercase">"CCM"</em>
                                    </span>
                                    <div class="flex items-center gap-2 text-[6px] uppercase tracking-wider text-white/60">
                                        <span>"Work"</span>
                                        <span>"Agencies"</span>
                                        <span>"Services"</span>
                                        <span>"Contact"</span>
                                    </div>
                                </div>

                                <div class="grid grid-cols-[1.35fr_0.85fr] gap-2.5 items-center my-auto pt-1.5">
                                    <div class="min-w-0">
                                        <div class="flex items-center gap-1 text-[5.5px] font-mono uppercase tracking-[0.16em] text-white/75 mb-1">
                                            <span class="w-1 h-1 rounded-full bg-[#eb5146] inline-block shrink-0"></span>
                                            <span class="truncate">"Roblox · Content Creator Manager"</span>
                                        </div>
                                        <div class="font-grotesk font-black text-[13px] sm:text-[14px] leading-[0.94] tracking-tight uppercase">
                                            <div>"THE"</div>
                                            <div>"CREATORS"</div>
                                            <div>
                                                "BEHIND "
                                                <span class="mikey-outline-text">"THE"</span>
                                            </div>
                                            <div>
                                                <span class="mikey-outline-text">"GAME."</span>
                                            </div>
                                        </div>
                                        <p class="mt-1.5 text-[5.5px] leading-[1.35] text-white/60 line-clamp-3">
                                            "I’m Mikey. I bring Roblox games and creators together, from finding the right people for a launch to keeping a community involved between updates."
                                        </p>
                                    </div>

                                    <div class="relative rounded-lg overflow-hidden border border-white/15 bg-[#151518] aspect-[4/4.3]">
                                        <img
                                            src="/public/images/mikey-portrait.jpg"
                                            alt="Mikey CCM hero showcase"
                                            class="w-full h-full object-cover object-top"
                                            loading="lazy"
                                        />
                                        <div class="absolute inset-x-0 bottom-0 bg-gradient-to-t from-black/90 via-black/50 to-transparent px-1.5 py-1 flex items-baseline justify-between gap-1">
                                            <span class="font-serif italic text-[7px] text-white">"Mikey"</span>
                                            <span class="font-mono text-[4.5px] uppercase tracking-wider text-white/70">"Creator Manager"</span>
                                        </div>
                                    </div>
                                </div>
                            </div>
                            <div class="mt-2.5 flex items-baseline gap-2 font-sans text-sm sm:text-[15px] text-[#202522]">
                                <span class="font-mono text-xs font-semibold text-[#595F5B]">"01"</span>
                                <span class="font-bold tracking-tight group-hover:text-[#176B5B] transition-colors">"Overview"</span>
                            </div>
                        </a>

                        <a href="https://mikeyccm.vercel.app/" target="_blank" rel="noopener noreferrer" class="group block focus:outline-none">
                            <div class="relative aspect-[16/10] rounded-xl overflow-hidden bg-[#dedede] border border-[#DADDD7] shadow-xs transition-transform duration-300 group-hover:-translate-y-1 grid grid-cols-[1.2fr_0.8fr] items-stretch">
                                <div class="relative overflow-hidden bg-[#d4d4d2]">
                                    <img
                                        src="/public/images/mikey-portrait.jpg"
                                        alt="Mikey CCM visual identity character"
                                        class="w-full h-full object-cover object-top scale-105"
                                        loading="lazy"
                                    />
                                </div>
                                <div class="p-3 flex flex-col justify-center gap-2 bg-[#e7e6e2]">
                                    <div class="flex-1 rounded-lg bg-[#7A1D1D] shadow-xs border border-black/10" title="Crimson Accent #7A1D1D"></div>
                                    <div class="flex-1 rounded-lg bg-[#FAF9F6] shadow-xs border border-black/10" title="Warm White #FAF9F6"></div>
                                    <div class="flex-1 rounded-lg bg-[#16181A] shadow-xs border border-black/10" title="Obsidian #16181A"></div>
                                </div>
                            </div>
                            <div class="mt-2.5 flex items-baseline gap-2 font-sans text-sm sm:text-[15px] text-[#202522]">
                                <span class="font-mono text-xs font-semibold text-[#595F5B]">"02"</span>
                                <span class="font-bold tracking-tight group-hover:text-[#176B5B] transition-colors">"Visual Identity"</span>
                            </div>
                        </a>

                        <a href="https://mikeyccm.vercel.app/#work" target="_blank" rel="noopener noreferrer" class="group block focus:outline-none">
                            <div class="relative aspect-[16/10] rounded-xl overflow-hidden bg-[#0b0b0d] border border-[#DADDD7]/80 shadow-xs transition-transform duration-300 group-hover:-translate-y-1 flex flex-col justify-between p-3.5 text-[#f5f4ef] select-none">
                                <div class="flex items-center justify-between text-[7px] font-sans border-b border-white/10 pb-1.5">
                                    <span class="font-extrabold tracking-tight text-[9px]">
                                        "Mikey"
                                        <em class="not-italic text-[#eb5146] ml-0.5 text-[7px] uppercase">"CCM"</em>
                                    </span>
                                    <div class="flex items-center gap-2 text-[6px] uppercase tracking-wider text-white/60">
                                        <span>"Work"</span>
                                        <span>"Agencies"</span>
                                        <span>"Services"</span>
                                        <span>"Contact"</span>
                                    </div>
                                </div>

                                <div class="my-auto pt-1">
                                    <div class="font-grotesk font-bold text-[12px] tracking-tight text-white mb-1.5">"Game Roster"</div>
                                    <div class="flex flex-wrap items-center gap-1 mb-2.5">
                                        <span class="px-2 py-0.5 rounded-full bg-[#f5f4ef] text-[#0b0b0d] font-sans text-[5.5px] font-bold">"All Games"</span>
                                        <span class="px-2 py-0.5 rounded-full border border-white/20 text-white/70 font-sans text-[5.5px]">"Active"</span>
                                        <span class="px-2 py-0.5 rounded-full border border-white/20 text-white/70 font-sans text-[5.5px]">"In Development"</span>
                                        <span class="px-2 py-0.5 rounded-full border border-white/20 text-white/70 font-sans text-[5.5px]">"Completed"</span>
                                    </div>

                                    <div class="grid grid-cols-3 gap-1.5">
                                        <div>
                                            <div class="aspect-[16/10] rounded overflow-hidden border border-white/15 bg-[#151518]">
                                                <img src="/public/images/mikey-deathball.jpg" alt="Deathball Roblox game artwork" class="w-full h-full object-cover" loading="lazy" />
                                            </div>
                                            <div class="mt-1 font-bold text-[6.5px] leading-tight truncate">"Deathball"</div>
                                            <div class="text-[5px] text-white/55">"Roblox"</div>
                                        </div>
                                        <div>
                                            <div class="aspect-[16/10] rounded overflow-hidden border border-white/15 bg-[#151518]">
                                                <img src="/public/images/mikey-anime-zero.jpg" alt="Anime Zero Roblox game artwork" class="w-full h-full object-cover" loading="lazy" />
                                            </div>
                                            <div class="mt-1 font-bold text-[6.5px] leading-tight truncate">"Anime Zero"</div>
                                            <div class="text-[5px] text-white/55">"Roblox"</div>
                                        </div>
                                        <div>
                                            <div class="aspect-[16/10] rounded overflow-hidden border border-white/15 bg-[#151518]">
                                                <img src="/public/images/mikey-meme-defence.jpg" alt="Meme Defence Roblox game artwork" class="w-full h-full object-cover" loading="lazy" />
                                            </div>
                                            <div class="mt-1 font-bold text-[6.5px] leading-tight truncate">"Meme Defence"</div>
                                            <div class="text-[5px] text-white/55">"Roblox"</div>
                                        </div>
                                    </div>
                                </div>
                            </div>
                            <div class="mt-2.5 flex items-baseline gap-2 font-sans text-sm sm:text-[15px] text-[#202522]">
                                <span class="font-mono text-xs font-semibold text-[#595F5B]">"03"</span>
                                <span class="font-bold tracking-tight group-hover:text-[#176B5B] transition-colors">"Interactions"</span>
                            </div>
                        </a>

                        <a href="https://mikeyccm.vercel.app/" target="_blank" rel="noopener noreferrer" class="group block focus:outline-none">
                            <div class="relative aspect-[16/10] rounded-xl overflow-hidden mikey-phone-backdrop border border-[#DADDD7] shadow-xs transition-transform duration-300 group-hover:-translate-y-1 flex items-center justify-center">
                                <div class="mikey-phone-frame w-[43%] max-w-[140px] h-[112%] rounded-[18px] bg-[#0d0d0f] border-[3px] border-[#26292c] p-2.5 pt-2 flex flex-col justify-between text-[#f5f4ef] overflow-hidden">
                                    <div class="w-8 h-1 rounded-full bg-white/15 mx-auto mb-1"></div>
                                    <div class="flex items-center justify-between text-[7px] mb-1.5">
                                        <span class="font-extrabold tracking-tight">
                                            "Mikey"
                                            <em class="not-italic text-[#eb5146] ml-0.5 text-[5.5px] uppercase">"CCM"</em>
                                        </span>
                                        <span class="flex flex-col gap-[2px] w-2.5">
                                            <span class="h-[1px] w-full bg-white/75 block"></span>
                                            <span class="h-[1px] w-full bg-white/75 block"></span>
                                            <span class="h-[1px] w-full bg-white/75 block"></span>
                                        </span>
                                    </div>
                                    <div class="font-grotesk font-black text-[11px] leading-[0.95] tracking-tight uppercase">
                                        <div>"THE"</div>
                                        <div>"CREATORS"</div>
                                        <div class="mikey-outline-text">"BEHIND"</div>
                                        <div class="mikey-outline-text">"THE GAME."</div>
                                    </div>
                                    <div class="mt-2 rounded-lg overflow-hidden border border-white/15 bg-[#151518] aspect-square">
                                        <img src="/public/images/mikey-portrait.jpg" alt="Mikey CCM mobile design preview" class="w-full h-full object-cover object-top" loading="lazy" />
                                    </div>
                                </div>
                            </div>
                            <div class="mt-2.5 flex items-baseline gap-2 font-sans text-sm sm:text-[15px] text-[#202522]">
                                <span class="font-mono text-xs font-semibold text-[#595F5B]">"04"</span>
                                <span class="font-bold tracking-tight group-hover:text-[#176B5B] transition-colors">"Mobile Design"</span>
                            </div>
                        </a>
                    </div>
                </article>
            </div>
        </section>
    }
}
