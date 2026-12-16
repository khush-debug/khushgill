use leptos::prelude::*;

use crate::components::character::CharacterSpinSection;
use crate::components::contact::ContactSection;
use crate::components::faq::FaqSection;
use crate::components::footer::FooterSection;
use crate::components::hero::HeroSection;
use crate::components::mikey_ccm::MikeyCcmShowcase;
use crate::components::modal::{CaseStudyModal, ToastBanner};
use crate::components::navigation::{FullscreenMenu, SiteHeader};
use crate::components::philosophy::PhilosophySection;
use crate::components::process_stack::ProcessStackSection;
use crate::components::projects::SelectedWorksSection;
use crate::components::scroll_fill::ScrollFillSection;
use crate::components::services::ServicesSection;

#[component]
pub fn App() -> impl IntoView {
    let (menu_open, set_menu_open) = signal(false);
    let (case_study_key, set_case_study_key) = signal(None::<&'static str>);
    let (toast_msg, _set_toast_msg) = signal(None::<String>);

    let open_case_study = Callback::new(move |key: &'static str| {
        set_case_study_key.set(Some(key));
        #[cfg(not(feature = "ssr"))]
        crate::utils::scroll::set_body_overflow(true);
    });

    let close_case_study = Callback::new(move |_: ()| {
        set_case_study_key.set(None);
        #[cfg(not(feature = "ssr"))]
        crate::utils::scroll::set_body_overflow(false);
    });

    let copy_email = Callback::new(move |_: ()| {
        #[cfg(not(feature = "ssr"))]
        {
            let set_toast = _set_toast_msg;
            crate::utils::scroll::copy_text("kgill3662@gmail.com", move |ok| {
                if ok {
                    set_toast.set(Some("Copied kgill3662@gmail.com to clipboard!".into()));
                    if let Some(win) = crate::utils::scroll::window() {
                        let cb = wasm_bindgen::closure::Closure::once(move || {
                            _set_toast_msg.set(None);
                        });
                        let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(
                            wasm_bindgen::JsCast::unchecked_ref(cb.as_ref()),
                            2800,
                        );
                        cb.forget();
                    }
                } else if let Some(win) = crate::utils::scroll::window() {
                    let _ = win.location().set_href("mailto:kgill3662@gmail.com");
                }
            });
        }
    });

    #[cfg(not(feature = "ssr"))]
    {
        Effect::new(move |_| {
            let anim_handle =
                send_wrapper::SendWrapper::new(crate::animations::engine::mount_all_animations());
            let esc_cb = send_wrapper::SendWrapper::new(wasm_bindgen::closure::Closure::<
                dyn FnMut(web_sys::KeyboardEvent),
            >::new(
                move |ev: web_sys::KeyboardEvent| {
                    if ev.key() == "Escape" {
                        if menu_open.get_untracked() {
                            set_menu_open.set(false);
                            crate::utils::scroll::set_body_overflow(false);
                        }
                        if case_study_key.get_untracked().is_some() {
                            set_case_study_key.set(None);
                            crate::utils::scroll::set_body_overflow(false);
                        }
                    }
                },
            ));
            if let Some(doc) = crate::utils::scroll::document() {
                let _ = doc.add_event_listener_with_callback(
                    "keydown",
                    wasm_bindgen::JsCast::unchecked_ref(esc_cb.as_ref()),
                );
            }
            on_cleanup(move || {
                anim_handle.take().dispose();
                let cb = esc_cb.take();
                if let Some(doc) = crate::utils::scroll::document() {
                    let _ = doc.remove_event_listener_with_callback(
                        "keydown",
                        wasm_bindgen::JsCast::unchecked_ref(cb.as_ref()),
                    );
                }
                drop(cb);
            });
        });
    }

    view! {
        <SiteHeader menu_open=menu_open set_menu_open=set_menu_open />
        <FullscreenMenu menu_open=menu_open set_menu_open=set_menu_open on_copy_email=copy_email />
        <main class="relative z-20 w-full bg-[#FAF9F6]">
            <HeroSection />
            <ServicesSection />
            <CharacterSpinSection />
            <SelectedWorksSection on_open_case_study=open_case_study />
            <MikeyCcmShowcase />
            <PhilosophySection />
            <ProcessStackSection />
            <ScrollFillSection />
            <FaqSection />
            <ContactSection on_copy_email=copy_email />
        </main>
        <FooterSection />
        <CaseStudyModal active_key=case_study_key on_close=close_case_study />
        <ToastBanner message=toast_msg />
    }
}
