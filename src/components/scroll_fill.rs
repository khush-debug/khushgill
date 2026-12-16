use leptos::prelude::*;

#[component]
pub fn ScrollFillSection() -> impl IntoView {
    let row1 = ["Five", "clear", "steps"];
    let row2 = ["built", "around", "every", "detail"];

    view! {
        <section id="scroll-fill-headline" class="relative z-30 w-full overflow-hidden bg-[#FAF9F6] px-6 py-28 md:py-40">
            <img
                src="https://cdn.jsdelivr.net/gh/rm-sjent/21st-assets@v1/img/object-plane.jpg"
                alt=""
                aria-hidden="true"
                loading="lazy"
                data-sf-floater=""
                data-drift="60,-80"
                data-rotate="-8,10"
                class="pointer-events-none absolute hidden mix-blend-multiply md:block will-change-transform"
                style="left: 74%; top: 8%; width: 190px; filter: brightness(1.07) contrast(1.06); mask-image: radial-gradient(closest-side, #000 72%, transparent 100%); -webkit-mask-image: radial-gradient(closest-side, #000 72%, transparent 100%);"
            />
            <img
                src="https://cdn.jsdelivr.net/gh/rm-sjent/21st-assets@v1/img/object-compass.jpg"
                alt=""
                aria-hidden="true"
                loading="lazy"
                data-sf-floater=""
                data-drift="40,-60"
                data-rotate="12,-14"
                class="pointer-events-none absolute hidden mix-blend-multiply md:block will-change-transform"
                style="left: 8%; top: 50%; width: 150px; filter: brightness(1.07) contrast(1.06); mask-image: radial-gradient(closest-side, #000 72%, transparent 100%); -webkit-mask-image: radial-gradient(closest-side, #000 72%, transparent 100%);"
            />
            <h2 class="relative mx-auto max-w-[1100px] text-center font-serif text-[clamp(38px,5.4vw,80px)] font-light leading-[1.06] tracking-[-0.025em]">
                <span class="flex flex-wrap justify-center gap-x-[0.24em]">
                    {row1
                        .iter()
                        .map(|&w| {
                            view! {
                                <span data-sf-word="" class="inline-block" style="color: rgba(32,37,34,0.16);">
                                    {w}
                                </span>
                            }
                        })
                        .collect_view()}
                </span>
                <span class="flex flex-wrap justify-center gap-x-[0.24em]">
                    {row2
                        .iter()
                        .map(|&w| {
                            view! {
                                <span data-sf-word="" class="inline-block" style="color: rgba(32,37,34,0.16);">
                                    {w}
                                </span>
                            }
                        })
                        .collect_view()}
                </span>
            </h2>
        </section>
    }
}
