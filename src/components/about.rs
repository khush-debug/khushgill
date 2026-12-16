use leptos::prelude::*;

#[component]
pub fn AboutHeader() -> impl IntoView {
    view! {
        <div class="reveal mb-12 md:mb-16 text-center max-w-3xl mx-auto">
            <span class="inline-flex items-center gap-2 font-mono text-xs font-bold uppercase tracking-[0.25em] text-[#2AA88F] mb-3">
                <span>">"</span>
                <span>"01 / Core Services"</span>
            </span>
            <h2 class="font-sans font-black text-3xl sm:text-4xl md:text-5xl lg:text-6xl tracking-tight leading-[1.08] mb-5 text-[#FAF9F6]">
                "Where Thoughtful Design Meets Clean Code."
            </h2>
            <p class="font-sans text-sm sm:text-base md:text-lg text-[#DADDD7]/80 leading-relaxed">
                "Combining user-centered design, modern frontend development, graphic design, and brand strategy to build digital experiences that perform seamlessly."
            </p>
        </div>
    }
}
