use leptos::prelude::*;
#[cfg(not(feature = "ssr"))]
use serde::Deserialize;

use crate::data::portfolio::CAPABILITIES;

#[cfg(not(feature = "ssr"))]
#[derive(Debug, Deserialize)]
struct FormSubmitResp {
    success: Option<serde_json::Value>,
    message: Option<String>,
}

#[derive(Clone, PartialEq)]
enum SubmitState {
    Idle,
    Sending,
    Sent,
    NeedsActivation,
    FallbackMailto,
}

#[component]
pub fn ContactSection(on_copy_email: Callback<()>) -> impl IntoView {
    let (first_name, set_first_name) = signal(String::new());
    let (last_name, set_last_name) = signal(String::new());
    let (email, set_email) = signal(String::new());
    let (subject, set_subject) = signal(String::new());
    let (message, set_message) = signal(String::new());
    let (state, _set_state) = signal(SubmitState::Idle);

    let on_submit = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        #[cfg(not(feature = "ssr"))]
        {
            let set_state = _set_state;
            let fname = first_name.get_untracked();
            let lname = last_name.get_untracked();
            let em = email.get_untracked();
            let subj_raw = subject.get_untracked();
            let subj = if subj_raw.trim().is_empty() {
                "New Portfolio Inquiry".to_string()
            } else {
                subj_raw
            };
            let msg = message.get_untracked();

            set_state.set(SubmitState::Sending);

            wasm_bindgen_futures::spawn_local(async move {
                let full_name = format!("{} {}", fname, lname).trim().to_string();
                let payload = serde_json::json!({
                    "_subject": format!("Portfolio Inquiry: {subj} ({fname} {lname})"),
                    "_captcha": "false",
                    "_template": "table",
                    "_replyto": em,
                    "name": full_name,
                    "email": em,
                    "subject": subj,
                    "message": msg,
                });

                let mut dispatched = false;
                let mut activation = false;

                if let (Some(win), Ok(body_str)) = (
                    crate::utils::scroll::window(),
                    serde_json::to_string(&payload),
                ) {
                    let opts = web_sys::RequestInit::new();
                    opts.set_method("POST");
                    opts.set_mode(web_sys::RequestMode::Cors);
                    opts.set_body(&wasm_bindgen::JsValue::from_str(&body_str));

                    if let Ok(headers) = web_sys::Headers::new() {
                        let _ = headers.set("Content-Type", "application/json");
                        let _ = headers.set("Accept", "application/json");
                        opts.set_headers(&headers);
                    }

                    if let Ok(req) = web_sys::Request::new_with_str_and_init(
                        "https://formsubmit.co/ajax/kgill3662@gmail.com",
                        &opts,
                    ) {
                        if let Ok(resp_val) =
                            wasm_bindgen_futures::JsFuture::from(win.fetch_with_request(&req)).await
                        {
                            if let Ok(resp) =
                                wasm_bindgen::JsCast::dyn_into::<web_sys::Response>(resp_val)
                            {
                                if let Ok(text_promise) = resp.text() {
                                    if let Ok(txt_val) =
                                        wasm_bindgen_futures::JsFuture::from(text_promise).await
                                    {
                                        if let Some(txt) = txt_val.as_string() {
                                            if let Ok(parsed) =
                                                serde_json::from_str::<FormSubmitResp>(&txt)
                                            {
                                                let ok_flag = matches!(
                                                    parsed.success,
                                                    Some(serde_json::Value::Bool(true))
                                                ) || matches!(
                                                    parsed
                                                        .success
                                                        .as_ref()
                                                        .and_then(|v| v.as_str()),
                                                    Some("true")
                                                );
                                                if resp.ok() && ok_flag {
                                                    dispatched = true;
                                                } else if parsed
                                                    .message
                                                    .as_deref()
                                                    .unwrap_or("")
                                                    .contains("Activation")
                                                {
                                                    activation = true;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                if dispatched {
                    set_state.set(SubmitState::Sent);
                    set_first_name.set(String::new());
                    set_last_name.set(String::new());
                    set_email.set(String::new());
                    set_subject.set(String::new());
                    set_message.set(String::new());
                } else if activation {
                    set_state.set(SubmitState::NeedsActivation);
                    set_first_name.set(String::new());
                    set_last_name.set(String::new());
                    set_email.set(String::new());
                    set_subject.set(String::new());
                    set_message.set(String::new());
                } else {
                    set_state.set(SubmitState::FallbackMailto);
                    if let Some(win) = crate::utils::scroll::window() {
                        let mailto = format!(
                            "mailto:kgill3662@gmail.com?subject={}&body={}",
                            js_sys::encode_uri_component(&subj),
                            js_sys::encode_uri_component(&format!(
                                "From: {fname} {lname} ({em})\n\n{msg}"
                            ))
                        );
                        let _ = win.location().set_href(&mailto);
                    }
                }
            });
        }
    };

    view! {
        <section
            id="contact"
            class="w-full relative z-30 teal-ambient-bg text-[#FAF9F6] font-sans px-6 md:px-16 lg:px-24 py-20 md:py-28 border-t border-white/10 overflow-hidden"
        >
            <div class="max-w-6xl mx-auto w-full">
                <div class="reveal mb-10 md:mb-12">
                    <span class="font-mono text-xs font-bold uppercase tracking-[0.2em] text-[#2AA88F] block mb-3">
                        "> Contact & Inquiries"
                    </span>
                    <h2 class="font-serif font-medium text-4xl sm:text-5xl md:text-6xl tracking-tight leading-[1.06] text-[#FAF9F6]">
                        "Contact "
                        <span class="italic text-[#2AA88F] font-normal">"Me."</span>
                    </h2>
                    <p class="font-sans text-sm sm:text-base text-[#DADDD7]/80 leading-relaxed mt-3 max-w-xl font-normal">
                        "Have a project in mind, an interface to design, or a website to build? Send a message below or reach out directly."
                    </p>
                </div>

                <div class="grid grid-cols-1 lg:grid-cols-12 gap-6 lg:gap-8 items-stretch">
                    <div class="lg:col-span-5 flex flex-col gap-5 sm:gap-6">
                        <div class="bg-[#161A18] text-[#FAF9F6] border border-white/15 rounded-2xl p-6 sm:p-7 flex flex-col justify-between gap-6 shadow-md">
                            <div class="flex items-center gap-4">
                                <div class="overflow-hidden rounded-xl w-16 h-16 sm:w-20 sm:h-20 shrink-0 border border-white/15 bg-[#105044]/20">
                                    <img
                                        src="/public/images/khushman-portrait.jpg"
                                        alt="Khushman Singh Gill"
                                        class="w-full h-full object-cover"
                                        style="object-position: center 22%;"
                                        loading="lazy"
                                    />
                                </div>
                                <div class="min-w-0">
                                    <h3 class="font-sans font-bold text-lg sm:text-xl text-white tracking-tight truncate">
                                        "Khushman Singh Gill"
                                    </h3>
                                    <p class="font-sans text-xs sm:text-sm text-[#DADDD7]/85 mt-0.5">
                                        "Designer & Frontend Developer"
                                    </p>
                                    <p class="font-mono text-[11px] text-[#DADDD7]/60 uppercase tracking-wider mt-1.5">
                                        "Punjab, India · Global Scope"
                                    </p>
                                </div>
                            </div>

                            <div class="space-y-3">
                                <button
                                    type="button"
                                    data-copy-email=""
                                    class="w-full px-4 py-3 rounded-xl bg-[#176B5B] hover:bg-[#105044] text-white transition-colors font-sans font-semibold text-xs sm:text-sm flex items-center justify-center gap-2 shadow-xs"
                                    on:click=move |_| on_copy_email.run(())
                                >
                                    <span>"Copy Email: kgill3662@gmail.com"</span>
                                    <span>"↗"</span>
                                </button>

                                <div class="flex items-center justify-between pt-3 border-t border-white/10 text-xs font-mono text-[#DADDD7]/85">
                                    <a
                                        href="https://mail.google.com/mail/?view=cm&fs=1&to=kgill3662@gmail.com"
                                        target="_blank"
                                        rel="noopener noreferrer"
                                        class="hover:text-white underline underline-offset-4 decoration-[#176B5B] transition-colors"
                                    >
                                        "Email Directly ↗"
                                    </a>
                                    <a
                                        href="https://instagram.com/kggills"
                                        target="_blank"
                                        rel="noopener noreferrer"
                                        class="hover:text-white underline underline-offset-4 decoration-[#176B5B] transition-colors"
                                    >
                                        "Instagram @kggills ↗"
                                    </a>
                                </div>
                            </div>
                        </div>

                        <div class="bg-[#FAF9F6] border border-[#DADDD7] rounded-2xl p-6 sm:p-7 flex-1 flex flex-col justify-between shadow-xs">
                            <div>
                                <span class="font-mono text-[11px] font-bold uppercase tracking-[0.18em] text-[#176B5B] block mb-5">
                                    "Services & Capabilities"
                                </span>

                                <div class="space-y-4">
                                    {CAPABILITIES
                                        .iter()
                                        .map(|cap| {
                                            view! {
                                                <div class="border-l-2 border-[#176B5B] pl-3.5">
                                                    <h4 class="text-sm md:text-base font-bold text-[#202522]">{cap.title}</h4>
                                                    <p class="text-xs font-medium text-[#595F5B] mt-0.5 leading-relaxed">
                                                        {cap.description}
                                                    </p>
                                                </div>
                                            }
                                        })
                                        .collect_view()}
                                </div>
                            </div>
                        </div>
                    </div>

                    <div class="lg:col-span-7 flex flex-col">
                        <div class="bg-[#FAF9F6] border-[1.5px] border-[#176B5B]/75 rounded-2xl p-6 sm:p-8 lg:p-10 shadow-xs h-full flex flex-col justify-between">
                            <div class="mb-6 pb-5 border-b border-[#DADDD7]">
                                <h3 class="font-serif font-medium text-2xl sm:text-3xl text-[#202522] tracking-tight">
                                    "Start a project"
                                </h3>
                                <p class="font-sans text-xs sm:text-sm text-[#595F5B] mt-1.5 leading-relaxed">
                                    "Share a quick overview of your idea, scope, or timeline and I’ll follow up directly."
                                </p>
                            </div>

                            <form
                                id="contact-form"
                                action="https://formsubmit.co/kgill3662@gmail.com"
                                method="POST"
                                class="flex-1 flex flex-col justify-between gap-5"
                                on:submit=on_submit
                            >
                                <div class="space-y-5">
                                    <div class="grid grid-cols-1 sm:grid-cols-2 gap-4 sm:gap-5">
                                        <div class="flex flex-col gap-1.5">
                                            <label for="firstName" class="font-mono text-[11px] font-bold uppercase tracking-wider text-[#202522]">
                                                "First Name *"
                                            </label>
                                            <input
                                                type="text"
                                                id="firstName"
                                                name="firstName"
                                                required=true
                                                placeholder="Khushman"
                                                prop:value=move || first_name.get()
                                                on:input=move |ev| set_first_name.set(event_target_value(&ev))
                                                class="w-full bg-[#F0EFEB]/65 border border-[#DADDD7] rounded-xl px-4 py-3 font-sans text-sm text-[#202522] placeholder:text-[#595F5B]/60 focus:outline-none focus:border-[#176B5B] focus:bg-[#FAF9F6] transition-colors"
                                            />
                                        </div>
                                        <div class="flex flex-col gap-1.5">
                                            <label for="lastName" class="font-mono text-[11px] font-bold uppercase tracking-wider text-[#202522]">
                                                "Last Name"
                                            </label>
                                            <input
                                                type="text"
                                                id="lastName"
                                                name="lastName"
                                                placeholder="Gill"
                                                prop:value=move || last_name.get()
                                                on:input=move |ev| set_last_name.set(event_target_value(&ev))
                                                class="w-full bg-[#F0EFEB]/65 border border-[#DADDD7] rounded-xl px-4 py-3 font-sans text-sm text-[#202522] placeholder:text-[#595F5B]/60 focus:outline-none focus:border-[#176B5B] focus:bg-[#FAF9F6] transition-colors"
                                            />
                                        </div>
                                    </div>

                                    <div class="grid grid-cols-1 sm:grid-cols-2 gap-4 sm:gap-5">
                                        <div class="flex flex-col gap-1.5">
                                            <label for="email" class="font-mono text-[11px] font-bold uppercase tracking-wider text-[#202522]">
                                                "Email *"
                                            </label>
                                            <input
                                                type="email"
                                                id="email"
                                                name="email"
                                                required=true
                                                placeholder="you@company.com"
                                                prop:value=move || email.get()
                                                on:input=move |ev| set_email.set(event_target_value(&ev))
                                                class="w-full bg-[#F0EFEB]/65 border border-[#DADDD7] rounded-xl px-4 py-3 font-sans text-sm text-[#202522] placeholder:text-[#595F5B]/60 focus:outline-none focus:border-[#176B5B] focus:bg-[#FAF9F6] transition-colors"
                                            />
                                        </div>
                                        <div class="flex flex-col gap-1.5">
                                            <label for="subject" class="font-mono text-[11px] font-bold uppercase tracking-wider text-[#202522]">
                                                "Subject *"
                                            </label>
                                            <input
                                                type="text"
                                                id="subject"
                                                name="subject"
                                                required=true
                                                placeholder="Website / Brand Inquiry"
                                                prop:value=move || subject.get()
                                                on:input=move |ev| set_subject.set(event_target_value(&ev))
                                                class="w-full bg-[#F0EFEB]/65 border border-[#DADDD7] rounded-xl px-4 py-3 font-sans text-sm text-[#202522] placeholder:text-[#595F5B]/60 focus:outline-none focus:border-[#176B5B] focus:bg-[#FAF9F6] transition-colors"
                                            />
                                        </div>
                                    </div>

                                    <div class="flex flex-col gap-1.5">
                                        <label for="message" class="font-mono text-[11px] font-bold uppercase tracking-wider text-[#202522]">
                                            "Message *"
                                        </label>
                                        <textarea
                                            id="message"
                                            name="message"
                                            rows="5"
                                            required=true
                                            placeholder="Describe your project goals, timeline, or scope..."
                                            prop:value=move || message.get()
                                            on:input=move |ev| set_message.set(event_target_value(&ev))
                                            class="w-full bg-[#F0EFEB]/65 border border-[#DADDD7] rounded-xl px-4 py-3 font-sans text-sm text-[#202522] placeholder:text-[#595F5B]/60 focus:outline-none focus:border-[#176B5B] focus:bg-[#FAF9F6] transition-colors resize-y min-h-[128px]"
                                        ></textarea>
                                    </div>
                                </div>

                                <div class="pt-2 flex flex-col gap-3">
                                    <button
                                        type="submit"
                                        disabled=move || state.get() == SubmitState::Sending
                                        class="w-full py-3.5 px-6 rounded-xl bg-[#176B5B] hover:bg-[#105044] text-white font-sans font-semibold text-sm transition-all flex items-center justify-center gap-2 shadow-xs group disabled:opacity-60"
                                    >
                                        <span>
                                            {move || match state.get() {
                                                SubmitState::Sending => "Sending Message...",
                                                SubmitState::Sent => "Message Sent Successfully ✓",
                                                SubmitState::NeedsActivation => "Form Activation Sent ✓",
                                                SubmitState::Idle | SubmitState::FallbackMailto => "Send Message",
                                            }}
                                        </span>
                                        <Show when=move || matches!(state.get(), SubmitState::Idle | SubmitState::FallbackMailto)>
                                            <span class="group-hover:translate-x-1 transition-transform duration-300">"→"</span>
                                        </Show>
                                    </button>

                                    <Show when=move || state.get() != SubmitState::Idle && state.get() != SubmitState::Sending>
                                        <div
                                            id="form-success"
                                            class="text-center text-xs font-mono font-bold pt-1"
                                            class=("text-[#176B5B]", move || state.get() == SubmitState::Sent)
                                            class=("text-amber-600", move || state.get() == SubmitState::NeedsActivation || state.get() == SubmitState::FallbackMailto)
                                        >
                                            {move || match state.get() {
                                                SubmitState::Sent => "✓ Message dispatched successfully. Khushman will be in touch soon.",
                                                SubmitState::NeedsActivation => "✓ Form submitted! Please click \"Activate Form\" in your email (kgill3662@gmail.com) to complete setup.",
                                                SubmitState::FallbackMailto => "Notice: opening your email client to send message directly...",
                                                _ => "",
                                            }}
                                        </div>
                                    </Show>
                                </div>
                            </form>
                        </div>
                    </div>
                </div>
            </div>
        </section>
    }
}
