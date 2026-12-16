use leptos::prelude::*;

#[component]
pub fn CharacterSpinSection() -> impl IntoView {
    view! {
        <section
            id="who-am-i"
            aria-labelledby="who-am-i-title"
            class="relative z-20 teal-ambient-bg text-[#FAF9F6] border-t border-white/10 overflow-x-clip"
        >
            <div class="who-scroll-runway">
                <div class="who-sticky-viewport sticky top-[68px] md:top-[72px] h-[calc(100svh-68px)] md:h-[calc(100svh-72px)] w-full flex items-center overflow-hidden">
                    <div class="w-full max-w-[1440px] mx-auto px-6 md:px-10 lg:px-12 grid grid-cols-1 lg:grid-cols-12 gap-5 lg:gap-10 xl:gap-14 items-center">
                        <div class="lg:col-span-5 flex items-center justify-center">
                            <div class="who-character-stage relative w-full max-w-[240px] sm:max-w-[300px] lg:max-w-[430px] aspect-[820/1080] max-h-[38svh] sm:max-h-[44svh] lg:max-h-[76svh] mx-auto flex items-center justify-center">
                                <video
                                    id="who-character-video"
                                    src="/public/videos/Khushman-360.mp4"
                                    muted=true
                                    playsinline=true
                                    preload="auto"
                                    aria-hidden="true"
                                    class="who-backing-video"
                                ></video>
                                <canvas
                                    id="who-character-canvas"
                                    width="820"
                                    height="1080"
                                    role="img"
                                    aria-label="360-degree rotating illustration of Khushman Singh Gill synced to page scroll"
                                    class="w-full h-full object-contain select-none pointer-events-none"
                                ></canvas>
                            </div>
                        </div>

                        <div class="lg:col-span-7 flex flex-col justify-center min-w-0">
                            <div class="flex flex-wrap items-center gap-3 mb-2 sm:mb-3">
                                <span class="inline-flex items-center gap-2 font-mono text-[11px] sm:text-xs font-bold uppercase tracking-[0.22em] text-[#2AA88F]">
                                    <span>">"</span>
                                    <span>"About & Identity"</span>
                                </span>
                            </div>

                            <h2
                                id="who-am-i-title"
                                class="font-serif font-medium text-3xl sm:text-5xl lg:text-[62px] xl:text-[72px] leading-[1.03] tracking-[-0.02em] text-[#FAF9F6]"
                            >
                                "Who "
                                <span class="italic text-[#2AA88F] font-normal">"am I?"</span>
                            </h2>

                            <div class="mt-4 sm:mt-6 rounded-2xl bg-[#176B5B]/20 border border-[#2AA88F]/30 backdrop-blur-md p-4 sm:p-6 md:p-7 shadow-[0_20px_50px_-24px_rgba(0,0,0,0.6)] max-w-2xl">
                                <h3 class="font-serif font-medium text-xl sm:text-3xl lg:text-[34px] text-[#FAF9F6] tracking-tight leading-snug">
                                    "I’m Khushman Singh Gill"
                                </h3>
                                <p class="font-sans text-xs sm:text-sm md:text-base text-[#DADDD7]/85 leading-relaxed mt-2 sm:mt-2.5 font-normal">
                                    "I’m a designer and frontend developer based in Punjab, India. I build websites and portfolios for creators and small businesses."
                                </p>
                            </div>

                            <div class="mt-4 sm:mt-6 pt-4 sm:pt-5 border-t border-white/15 max-w-2xl flex flex-wrap items-center gap-5 sm:gap-8">
                                <div class="inline-flex items-center gap-2.5 text-[#FAF9F6]">
                                    <span class="w-7 h-7 sm:w-8 sm:h-8 rounded-lg bg-white/10 border border-white/15 flex items-center justify-center shrink-0">
                                        <svg class="w-4 h-4 text-[#2AA88F]" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" aria-hidden="true">
                                            <path d="M9 4.5h3v5H9a2.5 2.5 0 0 1 0-5ZM12 4.5h3a2.5 2.5 0 0 1 0 5h-3v-5ZM9 9.5h3v5H9a2.5 2.5 0 0 1 0-5ZM12 9.5a2.5 2.5 0 1 1 5 0 2.5 2.5 0 0 1-5 0ZM9 14.5h3V17a2.5 2.5 0 1 1-3-2.5Z" />
                                        </svg>
                                    </span>
                                    <span class="font-sans text-xs sm:text-sm font-medium text-[#FAF9F6]/90">"Figma"</span>
                                </div>

                                <div class="inline-flex items-center gap-2.5 text-[#FAF9F6]">
                                    <span class="w-7 h-7 sm:w-8 sm:h-8 rounded-lg bg-[#0d2738] border border-[#31A8FF]/35 flex items-center justify-center font-sans font-bold text-[11px] sm:text-xs text-[#31A8FF] shrink-0">
                                        "Ps"
                                    </span>
                                    <span class="font-sans text-xs sm:text-sm font-medium text-[#FAF9F6]/90">"Photoshop"</span>
                                </div>

                                <div class="inline-flex items-center gap-2.5 text-[#FAF9F6]">
                                    <span class="w-7 h-7 sm:w-8 sm:h-8 rounded-lg bg-[#2a150b] border border-[#FF9A00]/35 flex items-center justify-center font-sans font-bold text-[11px] sm:text-xs text-[#FF9A00] shrink-0">
                                        "Ai"
                                    </span>
                                    <span class="font-sans text-xs sm:text-sm font-medium text-[#FAF9F6]/90">"Illustrator"</span>
                                </div>
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        </section>
    }
}
