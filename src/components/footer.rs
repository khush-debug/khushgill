use leptos::prelude::*;

#[component]
pub fn FooterSection() -> impl IntoView {
    view! {
        <div id="footer-reveal-wrapper" class="relative z-0 h-screen w-full overflow-hidden bg-[#202522] text-[#FAF9F6]">
            <div id="footer-parallax" class="h-full w-full" style="transform: translateY(-50%); will-change: transform;">
                <footer
                    id="footer-curtain"
                    class="bg-[#202522] text-[#FAF9F6] font-sans pt-14 md:pt-24 border-t border-[#DADDD7]/15 h-screen flex flex-col justify-between"
                >
                    <div
                        id="footer-meta-grid"
                        class="px-6 md:px-12 max-w-4xl mx-auto w-full flex flex-col sm:flex-row items-center sm:items-start justify-center gap-10 sm:gap-20 md:gap-28 text-center sm:text-left shrink-0"
                    >
                        <div class="flex flex-col items-center sm:items-start gap-1.5 max-w-xs">
                            <h3 class="font-mono text-xs font-bold uppercase tracking-[0.2em] mb-2.5 text-[#176B5B]">
                                "Identification"
                            </h3>
                            <p class="font-sans text-xs md:text-sm font-semibold uppercase tracking-wide leading-relaxed text-[#FAF9F6]">
                                "Khushman Singh Gill"
                            </p>
                            <p class="font-sans text-xs md:text-sm font-normal uppercase tracking-wide leading-relaxed text-[#DADDD7]/75">
                                "Frontend Developer · UI/UX Designer"
                                <br class="hidden sm:inline" />
                                " · Brand Strategist · Graphic Designer"
                            </p>
                            <p class="font-mono text-[11px] uppercase tracking-wider leading-relaxed text-[#DADDD7]/55 mt-1">
                                "Punjab / India"
                            </p>
                        </div>

                        <div class="flex flex-col items-center sm:items-start gap-1.5">
                            <h3 class="font-mono text-xs font-bold uppercase tracking-[0.2em] mb-2.5 text-[#176B5B]">
                                "Channels"
                            </h3>
                            <div class="flex flex-col items-center sm:items-start gap-2.5">
                                <a
                                    href="https://mail.google.com/mail/?view=cm&fs=1&to=kgill3662@gmail.com"
                                    target="_blank"
                                    rel="noopener noreferrer"
                                    class="font-sans text-xs md:text-sm font-medium uppercase tracking-wide underline underline-offset-4 decoration-[#176B5B] hover:decoration-[#FAF9F6] text-[#DADDD7] hover:text-[#FAF9F6] transition-colors w-fit flex items-center gap-1"
                                >
                                    "Email ↗"
                                </a>
                                <a
                                    href="https://www.instagram.com/kggills"
                                    target="_blank"
                                    rel="noopener noreferrer"
                                    class="font-sans text-xs md:text-sm font-medium uppercase tracking-wide underline underline-offset-4 decoration-[#176B5B] hover:decoration-[#FAF9F6] text-[#DADDD7] hover:text-[#FAF9F6] transition-colors w-fit flex items-center gap-1"
                                >
                                    "Instagram ↗"
                                </a>
                                <a
                                    href="https://github.com/khush-debug"
                                    target="_blank"
                                    rel="noopener noreferrer"
                                    class="font-sans text-xs md:text-sm font-medium uppercase tracking-wide underline underline-offset-4 decoration-[#176B5B] hover:decoration-[#FAF9F6] text-[#DADDD7] hover:text-[#FAF9F6] transition-colors w-fit flex items-center gap-1"
                                >
                                    "GitHub ↗"
                                </a>
                            </div>
                        </div>
                    </div>

                    <div
                        id="footer-big-name-box"
                        class="w-full flex-1 flex flex-col justify-center items-center overflow-hidden select-none pb-4"
                        style="transform: scale(0.8); opacity: 0; will-change: transform, opacity;"
                    >
                        <h2
                            id="footer-big-name"
                            class="font-sans font-black text-[16vw] sm:text-[16.8vw] md:text-[17.5vw] lg:text-[18vw] leading-[0.8] text-[#FAF9F6] uppercase tracking-tighter flex items-start justify-center whitespace-nowrap select-none"
                        >
                            "Khushman"
                        </h2>
                    </div>
                </footer>
            </div>
        </div>
    }
}
