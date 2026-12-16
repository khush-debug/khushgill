#[cfg(not(feature = "ssr"))]
use std::{cell::RefCell, rc::Rc};

#[cfg(not(feature = "ssr"))]
use wasm_bindgen::{prelude::*, JsCast};
#[cfg(not(feature = "ssr"))]
use web_sys::{
    AddEventListenerOptions, CanvasRenderingContext2d, Element, HtmlCanvasElement, HtmlElement,
    HtmlVideoElement, ImageData, IntersectionObserver, IntersectionObserverEntry,
    IntersectionObserverInit, PointerEvent, ResizeObserver, WebGlBuffer, WebGlProgram,
    WebGlRenderingContext, WebGlShader, WebGlTexture,
};

#[cfg(not(feature = "ssr"))]
use crate::animations::glass_folder_art;
#[cfg(not(feature = "ssr"))]
use crate::utils::scroll::{clamp, document, prefers_reduced_motion, window};

#[cfg(not(feature = "ssr"))]
type CleanupFn = Box<dyn FnOnce()>;
#[cfg(not(feature = "ssr"))]
type RafCallback = Rc<RefCell<Option<Closure<dyn FnMut()>>>>;
#[cfg(not(feature = "ssr"))]
type RafTimeCallback = Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>>;

#[cfg(not(feature = "ssr"))]
pub struct AnimationHandle {
    cleanups: Vec<CleanupFn>,
}

#[cfg(not(feature = "ssr"))]
impl AnimationHandle {
    fn new() -> Self {
        Self {
            cleanups: Vec::new(),
        }
    }

    fn push(&mut self, f: impl FnOnce() + 'static) {
        self.cleanups.push(Box::new(f));
    }

    pub fn dispose(mut self) {
        for f in self.cleanups.drain(..).rev() {
            f();
        }
    }
}

#[cfg(not(feature = "ssr"))]
fn add_listener<F>(
    target: &web_sys::EventTarget,
    event: &str,
    passive: bool,
    cleanups: &mut AnimationHandle,
    handler: F,
) where
    F: FnMut(web_sys::Event) + 'static,
{
    let cb = Closure::<dyn FnMut(web_sys::Event)>::new(handler);
    let opts = AddEventListenerOptions::new();
    opts.set_passive(passive);
    let _ = target.add_event_listener_with_callback_and_add_event_listener_options(
        event,
        cb.as_ref().unchecked_ref(),
        &opts,
    );
    let target_clone = target.clone();
    let event_name = event.to_string();
    cleanups.push(move || {
        let _ = target_clone
            .remove_event_listener_with_callback(&event_name, cb.as_ref().unchecked_ref());
        drop(cb);
    });
}

#[cfg(not(feature = "ssr"))]
fn add_pointer_listener<F>(
    target: &web_sys::EventTarget,
    event: &str,
    passive: bool,
    cleanups: &mut AnimationHandle,
    handler: F,
) where
    F: FnMut(PointerEvent) + 'static,
{
    let cb = Closure::<dyn FnMut(PointerEvent)>::new(handler);
    let opts = AddEventListenerOptions::new();
    opts.set_passive(passive);
    let _ = target.add_event_listener_with_callback_and_add_event_listener_options(
        event,
        cb.as_ref().unchecked_ref(),
        &opts,
    );
    let target_clone = target.clone();
    let event_name = event.to_string();
    cleanups.push(move || {
        let _ = target_clone
            .remove_event_listener_with_callback(&event_name, cb.as_ref().unchecked_ref());
        drop(cb);
    });
}

#[cfg(not(feature = "ssr"))]
fn observe_intersection(
    elements: &[Element],
    root_margin: &str,
    threshold: f64,
    cleanups: &mut AnimationHandle,
    mut on_entries: impl FnMut(Vec<IntersectionObserverEntry>, &IntersectionObserver) + 'static,
) {
    let cb_cell: Rc<RefCell<Option<IntersectionObserver>>> = Rc::new(RefCell::new(None));
    let cb_cell_inner = Rc::clone(&cb_cell);
    let cb = Closure::<dyn FnMut(js_sys::Array)>::new(move |entries: js_sys::Array| {
        if let Some(obs) = cb_cell_inner.borrow().as_ref() {
            let typed: Vec<IntersectionObserverEntry> = entries
                .iter()
                .filter_map(|v| v.dyn_into::<IntersectionObserverEntry>().ok())
                .collect();
            on_entries(typed, obs);
        }
    });
    let init = IntersectionObserverInit::new();
    init.set_root_margin(root_margin);
    init.set_threshold(&JsValue::from_f64(threshold));

    if let Ok(io) = IntersectionObserver::new_with_options(cb.as_ref().unchecked_ref(), &init) {
        for el in elements {
            io.observe(el);
        }
        *cb_cell.borrow_mut() = Some(io.clone());
        cleanups.push(move || {
            io.disconnect();
            drop(cb);
        });
    }
}

#[cfg(not(feature = "ssr"))]
fn query_all_elements(selector: &str) -> Vec<Element> {
    let Some(doc) = document() else {
        return Vec::new();
    };
    let Ok(list) = doc.query_selector_all(selector) else {
        return Vec::new();
    };
    let mut out = Vec::with_capacity(list.length() as usize);
    for i in 0..list.length() {
        if let Some(node) = list.item(i) {
            if let Ok(el) = node.dyn_into::<Element>() {
                out.push(el);
            }
        }
    }
    out
}

#[cfg(not(feature = "ssr"))]
fn is_doc_hidden() -> bool {
    document().map(|d| d.hidden()).unwrap_or(false)
}

#[cfg(not(feature = "ssr"))]
pub fn mount_all_animations() -> AnimationHandle {
    let mut handle = AnimationHandle::new();
    let swiped_away = Rc::new(RefCell::new(false));

    init_viewport_pause_manager(&mut handle, Rc::clone(&swiped_away));
    init_reveal_and_stomp(&mut handle);
    init_macbook_tilt(&mut handle, Rc::clone(&swiped_away));
    init_footer_reveal(&mut handle, Rc::clone(&swiped_away));
    init_scroll_fill_headline(&mut handle, Rc::clone(&swiped_away));
    init_step_stack(&mut handle, Rc::clone(&swiped_away));
    init_glass_folder_surfaces(&mut handle);
    init_character_360_spin(&mut handle, swiped_away);

    handle
}

#[cfg(not(feature = "ssr"))]
fn init_viewport_pause_manager(handle: &mut AnimationHandle, swiped_away: Rc<RefCell<bool>>) {
    let sync = |override_hidden: Option<bool>, sw: &Rc<RefCell<bool>>| {
        if let Some(h) = override_hidden {
            *sw.borrow_mut() = h;
        }
        let hidden = is_doc_hidden() || *sw.borrow();
        if let Some(doc) = document() {
            if let Some(root) = doc.document_element() {
                let _ = root
                    .class_list()
                    .toggle_with_force("is-page-hidden", hidden);
            }
        }
    };

    sync(Some(false), &swiped_away);

    if let Some(doc) = document() {
        let doc_target: web_sys::EventTarget = doc.clone().into();
        let sw1 = Rc::clone(&swiped_away);
        add_listener(&doc_target, "visibilitychange", true, handle, move |_| {
            if !is_doc_hidden() {
                *sw1.borrow_mut() = false;
            }
            let hidden = is_doc_hidden() || *sw1.borrow();
            if let Some(d) = document() {
                if let Some(root) = d.document_element() {
                    let _ = root
                        .class_list()
                        .toggle_with_force("is-page-hidden", hidden);
                }
            }
        });
    }

    if let Some(win) = window() {
        let win_target: web_sys::EventTarget = win.into();
        let sw_hide = Rc::clone(&swiped_away);
        add_listener(&win_target, "pagehide", true, handle, move |_| {
            *sw_hide.borrow_mut() = true;
            if let Some(d) = document().and_then(|d| d.document_element()) {
                let _ = d.class_list().toggle_with_force("is-page-hidden", true);
            }
        });
        let sw_show = Rc::clone(&swiped_away);
        add_listener(&win_target, "pageshow", true, handle, move |_| {
            *sw_show.borrow_mut() = false;
            let hidden = is_doc_hidden();
            if let Some(d) = document().and_then(|d| d.document_element()) {
                let _ = d.class_list().toggle_with_force("is-page-hidden", hidden);
            }
        });
    }

    let targets = query_all_elements(
        "section, footer, #footer-reveal-wrapper, .marquee-selected-works, .cta-stamp-btn, [class*=\"animate-\"]",
    );
    observe_intersection(&targets, "0px", 0.0, handle, |entries, _| {
        for e in entries {
            let _ = e
                .target()
                .class_list()
                .toggle_with_force("is-offscreen", !e.is_intersecting());
        }
    });
}

#[cfg(not(feature = "ssr"))]
fn init_reveal_and_stomp(handle: &mut AnimationHandle) {
    let reveals = query_all_elements(".reveal");
    if !reveals.is_empty() {
        observe_intersection(&reveals, "0px", 0.08, handle, |entries, _| {
            for e in entries {
                if e.is_intersecting() {
                    let _ = e.target().class_list().add_1("active");
                }
            }
        });
    }

    let stomps = query_all_elements("[data-stomp-group]");
    if !stomps.is_empty() {
        observe_intersection(
            &stomps,
            "0px 0px -24px 0px",
            0.12,
            handle,
            |entries, obs| {
                for e in entries {
                    if e.is_intersecting() {
                        let target = e.target();
                        let _ = target.class_list().add_1("is-stomped");
                        obs.unobserve(&target);
                    }
                }
            },
        );
    }
}

#[cfg(not(feature = "ssr"))]
#[derive(Default, Clone, Copy)]
struct TiltState {
    rx: f64,
    ry: f64,
    rz: f64,
    scale: f64,
    tx: f64,
    ty: f64,
    gx: f64,
    gy: f64,
}

#[cfg(not(feature = "ssr"))]
fn init_macbook_tilt(handle: &mut AnimationHandle, swiped_away: Rc<RefCell<bool>>) {
    if prefers_reduced_motion() {
        return;
    }
    let cards = query_all_elements("[data-macbook-card]");
    let Some(win) = window() else {
        return;
    };

    for card in cards {
        let Ok(Some(target_el)) = card.query_selector("[data-macbook-target]") else {
            continue;
        };
        let target: HtmlElement = target_el.unchecked_into();
        let glare: Option<HtmlElement> = card
            .query_selector(".macbook-glare")
            .ok()
            .flatten()
            .and_then(|e| e.dyn_into::<HtmlElement>().ok());
        let tilt_dir: f64 = card
            .get_attribute("data-tilt-dir")
            .and_then(|s| s.parse::<f64>().ok())
            .unwrap_or(1.0);

        struct CardAnim {
            hovered: bool,
            running: bool,
            cur: TiltState,
            dst: TiltState,
        }
        let state = Rc::new(RefCell::new(CardAnim {
            hovered: false,
            running: false,
            cur: TiltState {
                scale: 1.0,
                gx: 50.0,
                gy: 40.0,
                ..Default::default()
            },
            dst: TiltState {
                scale: 1.0,
                gx: 50.0,
                gy: 40.0,
                ..Default::default()
            },
        }));

        let raf_cb: RafCallback = Rc::new(RefCell::new(None));
        let raf_cb_ref = Rc::clone(&raf_cb);
        let state_tick = Rc::clone(&state);
        let target_tick = target.clone();
        let glare_tick = glare.clone();
        let win_tick = win.clone();
        let sw_tick = Rc::clone(&swiped_away);

        *raf_cb.borrow_mut() = Some(Closure::new(move || {
            if is_doc_hidden() || *sw_tick.borrow() {
                state_tick.borrow_mut().running = false;
                return;
            }
            let mut st = state_tick.borrow_mut();
            let ease = if st.hovered { 0.14 } else { 0.11 };
            let d = st.dst;
            st.cur.rx += (d.rx - st.cur.rx) * ease;
            st.cur.ry += (d.ry - st.cur.ry) * ease;
            st.cur.rz += (d.rz - st.cur.rz) * ease;
            st.cur.scale += (d.scale - st.cur.scale) * ease;
            st.cur.tx += (d.tx - st.cur.tx) * ease;
            st.cur.ty += (d.ty - st.cur.ty) * ease;
            st.cur.gx += (d.gx - st.cur.gx) * ease;
            st.cur.gy += (d.gy - st.cur.gy) * ease;

            let transform_str = format!(
                "translate3d({:.2}px, {:.2}px, 0) rotateX({:.2}deg) rotateY({:.2}deg) rotateZ({:.2}deg) scale({:.4})",
                st.cur.tx, st.cur.ty, st.cur.rx, st.cur.ry, st.cur.rz, st.cur.scale
            );
            let _ = target_tick
                .style()
                .set_property("transform", &transform_str);

            if let Some(g) = &glare_tick {
                let _ = g
                    .style()
                    .set_property("--glare-x", &format!("{:.1}%", st.cur.gx));
                let _ = g
                    .style()
                    .set_property("--glare-y", &format!("{:.1}%", st.cur.gy));
            }

            let settled = !st.hovered
                && st.cur.rx.abs() < 0.02
                && st.cur.ry.abs() < 0.02
                && st.cur.rz.abs() < 0.02
                && (st.cur.scale - 1.0).abs() < 0.0005
                && st.cur.tx.abs() < 0.05
                && st.cur.ty.abs() < 0.05;

            if settled {
                let _ = target_tick.style().set_property(
                    "transform",
                    "translate3d(0, 0, 0) rotateX(0deg) rotateY(0deg) rotateZ(0deg) scale(1)",
                );
                st.running = false;
                return;
            }
            if let Some(cb) = raf_cb_ref.borrow().as_ref() {
                let _ = win_tick.request_animation_frame(cb.as_ref().unchecked_ref());
            }
        }));

        let wake_loop = |st: &Rc<RefCell<CardAnim>>, cb: &RafCallback, w: &web_sys::Window| {
            let mut s = st.borrow_mut();
            if !s.running && !is_doc_hidden() {
                s.running = true;
                if let Some(fn_ref) = cb.borrow().as_ref() {
                    let _ = w.request_animation_frame(fn_ref.as_ref().unchecked_ref());
                }
            }
        };

        let card_target: web_sys::EventTarget = card.clone().into();
        let st_enter = Rc::clone(&state);
        let cb_enter = Rc::clone(&raf_cb);
        let w_enter = win.clone();
        add_pointer_listener(&card_target, "pointerenter", true, handle, move |e| {
            if e.pointer_type() == "touch" {
                return;
            }
            {
                let mut s = st_enter.borrow_mut();
                s.hovered = true;
                s.dst.scale = 1.1;
                s.dst.rz = 3.0 * tilt_dir;
            }
            wake_loop(&st_enter, &cb_enter, &w_enter);
        });

        let st_move = Rc::clone(&state);
        let cb_move = Rc::clone(&raf_cb);
        let w_move = win.clone();
        let card_move = card.clone();
        add_pointer_listener(&card_target, "pointermove", true, handle, move |e| {
            if e.pointer_type() == "touch" {
                return;
            }
            let r = card_move.get_bounding_client_rect();
            if r.width() <= 0.0 || r.height() <= 0.0 {
                return;
            }
            let nx = ((e.client_x() as f64 - r.left()) / r.width()) * 2.0 - 1.0;
            let ny = ((e.client_y() as f64 - r.top()) / r.height()) * 2.0 - 1.0;
            {
                let mut s = st_move.borrow_mut();
                s.hovered = true;
                s.dst.rx = -ny * 3.5;
                s.dst.ry = nx * 4.5;
                s.dst.rz = 3.0 * tilt_dir + nx * 0.8;
                s.dst.scale = 1.1;
                s.dst.tx = -nx * 6.0;
                s.dst.ty = -ny * 5.0;
                s.dst.gx = 50.0 + nx * 38.0;
                s.dst.gy = 40.0 + ny * 32.0;
            }
            wake_loop(&st_move, &cb_move, &w_move);
        });

        for leave_ev in ["pointerleave", "pointercancel"] {
            let st_leave = Rc::clone(&state);
            let cb_leave = Rc::clone(&raf_cb);
            let w_leave = win.clone();
            add_pointer_listener(&card_target, leave_ev, true, handle, move |_| {
                {
                    let mut s = st_leave.borrow_mut();
                    s.hovered = false;
                    s.dst = TiltState {
                        scale: 1.0,
                        gx: 50.0,
                        gy: 40.0,
                        ..Default::default()
                    };
                }
                wake_loop(&st_leave, &cb_leave, &w_leave);
            });
        }

        let raf_drop = Rc::clone(&raf_cb);
        handle.push(move || {
            *raf_drop.borrow_mut() = None;
        });
    }
}

#[cfg(not(feature = "ssr"))]
fn init_footer_reveal(handle: &mut AnimationHandle, swiped_away: Rc<RefCell<bool>>) {
    let Some(doc) = document() else {
        return;
    };
    let Some(win) = window() else {
        return;
    };
    let (Some(wrapper), Some(parallax), Some(big_name)) = (
        doc.get_element_by_id("footer-reveal-wrapper"),
        doc.get_element_by_id("footer-parallax")
            .and_then(|e| e.dyn_into::<HtmlElement>().ok()),
        doc.get_element_by_id("footer-big-name-box")
            .and_then(|e| e.dyn_into::<HtmlElement>().ok()),
    ) else {
        return;
    };
    let meta_grid: Option<HtmlElement> = doc
        .get_element_by_id("footer-meta-grid")
        .and_then(|e| e.dyn_into::<HtmlElement>().ok());

    let visible = Rc::new(RefCell::new(false));
    let wrapper_clone = wrapper.clone();
    let parallax_clone = parallax.clone();
    let big_name_clone = big_name.clone();
    let meta_clone = meta_grid.clone();
    let win_clone = win.clone();

    let update = Rc::new(move || {
        let rect = wrapper_clone.get_bounding_client_rect();
        let vh = win_clone
            .inner_height()
            .ok()
            .and_then(|v| v.as_f64())
            .unwrap_or(900.0);
        let wrapper_html: HtmlElement = wrapper_clone.clone().unchecked_into();
        let total = (wrapper_html.offset_height() as f64).max(vh).max(1.0);
        let progress = clamp((vh - rect.top()) / total, 0.0, 1.0);

        let translate_y = -50.0 + progress * 50.0;
        let _ = parallax_clone.style().set_property(
            "transform",
            &format!("translate3d(0, {:.3}%, 0)", translate_y),
        );
        let scale = 0.8 + progress * 0.2;
        let _ = big_name_clone
            .style()
            .set_property("transform", &format!("scale({:.4})", scale));
        let _ = big_name_clone
            .style()
            .set_property("opacity", &format!("{:.4}", progress));

        if let Some(mg) = &meta_clone {
            if progress > 0.15 {
                let _ = mg.style().set_property("opacity", "1");
                let _ = mg
                    .style()
                    .set_property("transform", "translate3d(0, 0px, 0)");
                let _ = mg.style().set_property(
                    "transition",
                    "opacity 0.6s cubic-bezier(0.22, 1, 0.36, 1), transform 0.6s cubic-bezier(0.22, 1, 0.36, 1)",
                );
            } else {
                let _ = mg.style().set_property("opacity", "0");
                let _ = mg
                    .style()
                    .set_property("transform", "translate3d(0, 15px, 0)");
            }
        }
    });

    let vis_io = Rc::clone(&visible);
    let upd_io = Rc::clone(&update);
    observe_intersection(&[wrapper], "120px 0px", 0.0, handle, move |entries, _| {
        for e in entries {
            let is_in = e.is_intersecting();
            *vis_io.borrow_mut() = is_in;
            if is_in {
                upd_io();
            }
        }
    });

    let win_target: web_sys::EventTarget = win.clone().into();
    let vis_sc = Rc::clone(&visible);
    let sw_sc = Rc::clone(&swiped_away);
    let upd_sc = Rc::clone(&update);
    add_listener(&win_target, "scroll", true, handle, move |_| {
        if *vis_sc.borrow() && !is_doc_hidden() && !*sw_sc.borrow() {
            upd_sc();
        }
    });
    let vis_rz = Rc::clone(&visible);
    let upd_rz = Rc::clone(&update);
    add_listener(&win_target, "resize", true, handle, move |_| {
        if *vis_rz.borrow() {
            upd_rz();
        }
    });
    update();
}

#[cfg(not(feature = "ssr"))]
fn init_scroll_fill_headline(handle: &mut AnimationHandle, swiped_away: Rc<RefCell<bool>>) {
    let Some(doc) = document() else {
        return;
    };
    let Some(win) = window() else {
        return;
    };
    let Some(sec) = doc.get_element_by_id("scroll-fill-headline") else {
        return;
    };
    let words: Vec<HtmlElement> = query_all_elements("#scroll-fill-headline [data-sf-word]")
        .into_iter()
        .filter_map(|e| e.dyn_into::<HtmlElement>().ok())
        .collect();
    let floaters: Vec<(HtmlElement, f64, f64, f64, f64)> =
        query_all_elements("#scroll-fill-headline [data-sf-floater]")
            .into_iter()
            .filter_map(|e| {
                let d: Vec<f64> = e
                    .get_attribute("data-drift")
                    .unwrap_or_default()
                    .split(',')
                    .filter_map(|s| s.trim().parse().ok())
                    .collect();
                let r: Vec<f64> = e
                    .get_attribute("data-rotate")
                    .unwrap_or_default()
                    .split(',')
                    .filter_map(|s| s.trim().parse().ok())
                    .collect();
                let he = e.dyn_into::<HtmlElement>().ok()?;
                Some((
                    he,
                    *d.first().unwrap_or(&0.0),
                    *d.get(1).unwrap_or(&0.0),
                    *r.first().unwrap_or(&0.0),
                    *r.get(1).unwrap_or(&0.0),
                ))
            })
            .collect();

    if prefers_reduced_motion() {
        for w in &words {
            let _ = w.style().set_property("color", "rgba(32, 37, 34, 1)");
        }
        return;
    }

    let visible = Rc::new(RefCell::new(false));
    let sec_clone = sec.clone();
    let win_clone = win.clone();
    let update = Rc::new(move || {
        let rect = sec_clone.get_bounding_client_rect();
        let vh = win_clone
            .inner_height()
            .ok()
            .and_then(|v| v.as_f64())
            .unwrap_or(900.0)
            .max(1.0);
        let start_top = vh * 0.8;
        let end_top = vh * 0.45 - rect.height();
        let progress = clamp(
            (start_top - rect.top()) / (start_top - end_top).max(1.0),
            0.0,
            1.0,
        );
        let total = words.len().max(1) as f64;
        for (k, w) in words.iter().enumerate() {
            let start = (k as f64) / total;
            let end = ((k as f64) + 1.5) / total;
            let t = clamp((progress - start) / (end - start).max(0.001), 0.0, 1.0);
            let alpha = 0.16 + t * (1.0 - 0.16);
            let _ = w
                .style()
                .set_property("color", &format!("rgba(32, 37, 34, {:.3})", alpha));
        }
        for (el, d0, d1, r0, r1) in &floaters {
            let y = d0 + progress * (d1 - d0);
            let rot = r0 + progress * (r1 - r0);
            let _ = el.style().set_property(
                "transform",
                &format!("translate3d(0, {:.1}px, 0) rotate({:.2}deg)", y, rot),
            );
        }
    });

    let vis_io = Rc::clone(&visible);
    let upd_io = Rc::clone(&update);
    observe_intersection(&[sec], "120px 0px", 0.0, handle, move |entries, _| {
        for e in entries {
            let is_in = e.is_intersecting();
            *vis_io.borrow_mut() = is_in;
            if is_in {
                upd_io();
            }
        }
    });

    let win_target: web_sys::EventTarget = win.into();
    let vis_sc = Rc::clone(&visible);
    let sw_sc = Rc::clone(&swiped_away);
    let upd_sc = Rc::clone(&update);
    add_listener(&win_target, "scroll", true, handle, move |_| {
        if *vis_sc.borrow() && !is_doc_hidden() && !*sw_sc.borrow() {
            upd_sc();
        }
    });
    update();
}

#[cfg(not(feature = "ssr"))]
fn build_step_card_face(num: &str, title: &str, line: &str, idx: usize, total: usize) -> String {
    let mut bars = String::new();
    for j in 0..total {
        let bg = if j <= idx {
            "var(--step-accent, #176B5B)"
        } else {
            "var(--step-track, rgba(32,37,34,0.12))"
        };
        bars.push_str(&format!(
            "<span class=\"h-[1.1cqw] flex-1 rounded-full\" style=\"background: {bg};\"></span>"
        ));
    }
    let content = format!(
        "<div class=\"step-card-face h-full w-full bg-[var(--step-bg,#FAF9F6)] text-[var(--step-ink,#202522)]\">\
           <div class=\"flex h-full flex-col px-[8cqw] pt-[11cqw] pb-[8cqw]\">\
             <span class=\"text-[30cqw] leading-[0.78] font-light tracking-[-0.07em] text-[var(--step-accent,#176B5B)]\">{num}</span>\
             <span class=\"mt-auto text-[9cqw] leading-[1.02] font-medium tracking-[-0.035em]\">{title}</span>\
             <span class=\"mt-[2.5cqw] text-[4.6cqw] leading-[1.35] text-[var(--step-mute,#595F5B)]\">{line}</span>\
             <span class=\"mt-[7cqw] flex gap-[1.6cqw]\">{bars}</span>\
           </div>\
         </div>"
    );
    format!(
        "<div class=\"absolute inset-0\">{content}</div>\
         <div class=\"step-mask-overlay absolute inset-0\">{content}</div>\
         <span class=\"pointer-events-none absolute inset-0\" style=\"background: linear-gradient(0deg, transparent 35%, #121513); opacity: var(--sh);\"></span>\
         <span class=\"pointer-events-none absolute inset-0 bg-[#121513]\" style=\"opacity: var(--dim);\"></span>"
    )
}

#[cfg(not(feature = "ssr"))]
fn build_strip_tree(face_html: &str, k: usize, seg: usize) -> String {
    let top = 1.0 - ((k + 1) as f64) / (seg as f64);
    let bottom = (k as f64) / (seg as f64);
    let pct_top = format!("calc({:.3}% - 1px)", top * 100.0);
    let pct_bot = format!("calc({:.3}% - 1px)", bottom * 100.0);
    let child = if k + 1 < seg {
        build_strip_tree(face_html, k + 1, seg)
    } else {
        String::new()
    };
    let bottom_style = if k == 0 { "0" } else { "100%" };
    let height_style = if k == 0 {
        format!("{}%", 100.0 / (seg as f64))
    } else {
        "100%".to_string()
    };
    let transform_style = if k == 0 {
        ""
    } else {
        "transform: rotateX(calc(var(--c) * 1deg));"
    };
    let inner_top = -(((seg - 1 - k) * 100) as isize);
    let inner_h = seg * 100;
    format!(
        "<div class=\"absolute left-0 w-full [transform-style:preserve-3d]\" style=\"bottom: {bottom_style}; height: {height_style}; transform-origin: 50% 100%; {transform_style}\">\
           <div class=\"absolute left-0 w-full overflow-hidden\" style=\"top: {inner_top}%; height: {inner_h}%; border-radius: var(--radius); clip-path: inset({pct_top} 0 {pct_bot} 0);\">\
             {face_html}\
           </div>\
           {child}\
         </div>"
    )
}

#[cfg(not(feature = "ssr"))]
fn init_step_stack(handle: &mut AnimationHandle, swiped_away: Rc<RefCell<bool>>) {
    let Some(doc) = document() else {
        return;
    };
    let Some(win) = window() else {
        return;
    };
    let (Some(sec), Some(pane)) = (
        doc.get_element_by_id("process-stack"),
        doc.get_element_by_id("step-stack-panel")
            .and_then(|e| e.dyn_into::<HtmlElement>().ok()),
    ) else {
        return;
    };
    let Ok(Some(deck)) = pane.query_selector("[data-deck]") else {
        return;
    };
    let deck_html: HtmlElement = deck.clone().unchecked_into();
    let band: Option<HtmlElement> = pane
        .query_selector("[data-band]")
        .ok()
        .flatten()
        .and_then(|e| e.dyn_into::<HtmlElement>().ok());
    let unit: Option<HtmlElement> = pane
        .query_selector("[data-unit]")
        .ok()
        .flatten()
        .and_then(|e| e.dyn_into::<HtmlElement>().ok());

    const SEG: usize = 16;
    const CURL: f64 = 110.0;
    const BOUNCE: f64 = 0.5;
    const ASPECT: f64 = 1.12;

    let steps = crate::data::portfolio::PROCESS_STEPS;
    let reduced = prefers_reduced_motion();
    let mut cards: Vec<HtmlElement> = Vec::with_capacity(steps.len());

    deck.set_inner_html("");
    for (i, step) in steps.iter().enumerate() {
        if let Ok(card) = doc.create_element("div") {
            let _ = card.set_attribute("data-step", "");
            let _ = card.set_attribute(
                "class",
                "absolute top-0 left-0 will-change-transform [transform-style:preserve-3d]",
            );
            let card_html: HtmlElement = card.clone().unchecked_into();
            let _ = card_html.style().set_property("visibility", "hidden");
            let _ = card_html.style().set_property("transform-origin", "50% 0%");

            let face = build_step_card_face(step.number, step.title, step.line, i, steps.len());
            let tree = build_strip_tree(&face, 0, SEG);
            card.set_inner_html(&format!(
                "<div class=\"absolute inset-0 [transform-style:preserve-3d]\">{tree}</div>\
                 <div class=\"absolute inset-0 overflow-hidden shadow-[0_30px_60px_-30px_rgba(0,0,0,0.7)]\" style=\"border-radius: var(--radius); visibility: hidden;\">{face}</div>"
            ));
            let _ = deck.append_child(&card);
            cards.push(card_html);
        }
    }

    struct DeckState {
        then_ms: f64,
        clock: f64,
        p: f64,
        last_p: f64,
        w: f64,
        h: f64,
        card_w: f64,
        card_h: f64,
        unit_w: f64,
        running: bool,
        visible: bool,
        springs: Vec<(f64, f64)>,
        lean: (f64, f64),
    }

    let n = cards.len();
    let state = Rc::new(RefCell::new(DeckState {
        then_ms: win.performance().map(|p| p.now()).unwrap_or(0.0),
        clock: 0.0,
        p: -1.0,
        last_p: 0.0,
        w: 0.0,
        h: 0.0,
        card_w: 300.0,
        card_h: 336.0,
        unit_w: 1.0,
        running: false,
        visible: false,
        springs: vec![(if reduced { 1.0 } else { 0.0 }, 0.0); n],
        lean: (0.0, 0.0),
    }));

    let layout = {
        let state_l = Rc::clone(&state);
        let pane_l = pane.clone();
        let deck_l = deck_html.clone();
        let unit_l = unit.clone();
        let cards_l = cards.clone();
        Rc::new(move || {
            let mut st = state_l.borrow_mut();
            let pw = (pane_l.client_width() as f64).max(320.0);
            let ph = (pane_l.client_height() as f64).max(400.0);
            let cw = if pw < 640.0 {
                (pw * 0.72).min(320.0)
            } else {
                (pw * 0.25).min(340.0).min((ph * 0.52) / ASPECT)
            };
            let ch = cw * ASPECT;
            st.w = pw;
            st.h = ph;
            st.card_w = cw;
            st.card_h = ch;
            st.unit_w = unit_l
                .as_ref()
                .map(|u| (u.offset_width() as f64).max(1.0))
                .unwrap_or(1.0);
            for el in &cards_l {
                let _ = el.style().set_property("width", &format!("{:.1}px", cw));
                let _ = el.style().set_property("height", &format!("{:.1}px", ch));
                let _ = el.style().set_property(
                    "margin",
                    &format!("{:.1}px 0 0 {:.1}px", -ch * 0.5, -cw * 0.5),
                );
            }
            let _ = deck_l
                .style()
                .set_property("perspective", &format!("{:.0}px", (pw * 0.9).max(800.0)));
        })
    };

    layout();

    let raf_cb: RafTimeCallback = Rc::new(RefCell::new(None));
    let raf_ref = Rc::clone(&raf_cb);
    let state_f = Rc::clone(&state);
    let sec_f = sec.clone();
    let pane_f = pane.clone();
    let band_f = band.clone();
    let cards_f = cards.clone();
    let win_f = win.clone();
    let sw_f = Rc::clone(&swiped_away);

    *raf_cb.borrow_mut() = Some(Closure::new(move |now: f64| {
        if is_doc_hidden() || *sw_f.borrow() || !state_f.borrow().visible {
            state_f.borrow_mut().running = false;
            return;
        }
        let mut st = state_f.borrow_mut();
        let dt = ((now - st.then_ms) / 1000.0).clamp(0.0, 0.05);
        st.then_ms = now;
        st.clock += dt;

        let rect = sec_f.get_bounding_client_rect();
        let target = if reduced {
            0.86
        } else {
            clamp(-rect.top() / (rect.height() - st.h).max(1.0), 0.0, 1.0)
        };
        if st.p < 0.0 {
            st.p = target;
        } else {
            st.p += (target - st.p) * (1.0 - (-dt * 6.0).exp());
        }
        let _ = pane_f.style().set_property("--p", &format!("{:.4}", st.p));
        let speed = (st.p - st.last_p) / dt.max(1e-3);
        st.last_p = st.p;

        const FIRST: f64 = 0.07;
        const LAST: f64 = 0.9;
        let gap = if n > 1 {
            (LAST - FIRST) / (n as f64)
        } else {
            LAST - FIRST
        };
        let rise = (gap * 0.7).min(0.1);
        let k: f64 = 110.0;
        let c = 2.0 * k.sqrt() * (1.0 - BOUNCE * 0.55);
        let sub = (dt / 0.008).ceil().max(1.0) as usize;
        let h_step = dt / (sub as f64);

        let p_cur = st.p;
        for (i, sp) in st.springs.iter_mut().enumerate() {
            let goal = if reduced {
                1.0
            } else {
                clamp((p_cur - FIRST - (i as f64) * gap) / rise, 0.0, 1.0)
            };
            for _ in 0..sub {
                sp.1 += (k * (goal - sp.0) - c * sp.1) * h_step;
                sp.0 += sp.1 * h_step;
            }
        }

        let lean_goal = if reduced {
            0.0
        } else {
            clamp(speed * 26.0, -1.0, 1.0)
        };
        let lean_c = 2.0 * 40.0_f64.sqrt() * 0.7;
        for _ in 0..sub {
            st.lean.1 += (40.0 * (lean_goal - st.lean.0) - lean_c * st.lean.1) * h_step;
            st.lean.0 += st.lean.1 * h_step;
        }

        let lean_x = st.lean.0;
        let clock = st.clock;
        let half_h = st.h * 0.5;
        let card_h = st.card_h;

        for (i, el) in cards_f.iter().enumerate() {
            let x = clamp(st.springs[i].0, -0.1, 1.15);
            let up = clamp(x, 0.0, 1.0);
            if x <= 0.001 && !reduced {
                let _ = el.style().set_property("visibility", "hidden");
                continue;
            }
            let _ = el.style().set_property("visibility", "visible");
            let mut over = 0.0;
            for sp in st.springs.iter().take(n).skip(i + 1) {
                over += clamp(sp.0, 0.0, 1.0);
            }
            let rest = up * (1.0 - over.min(1.0));
            let sway = (clock * 0.8 + (i as f64) * 1.7).sin();
            let y =
                (1.0 - x) * (half_h + card_h * 0.95) - over * card_h * 0.075 + sway * 3.0 * rest;
            let z = (std::f64::consts::PI * up).sin() * 60.0;
            let rx = 12.0 * (1.0 - up) + lean_x * 8.0 * up;
            let sign = if i % 2 == 1 { 1.0 } else { -1.0 };
            let rz = sign * 7.0 * (1.0 - up).powf(1.5)
                + (clock * 0.6 + (i as f64) * 1.3).sin() * 0.8 * rest;
            let scale = 1.0 - over * 0.05;

            let _ = el.style().set_property(
                "transform",
                &format!(
                    "translate3d(0, {:.1}px, {:.1}px) rotateX({:.2}deg) rotateZ({:.2}deg) scale({:.4})",
                    y, z, rx, rz, scale
                ),
            );

            let bend = if reduced {
                0.0
            } else {
                CURL * (1.0 - up).powf(1.4)
            };
            let _ = el
                .style()
                .set_property("--c", &format!("{:.3}", bend / ((SEG - 1) as f64)));
            let flat = bend < 0.3;
            let kids = el.children();
            if let Some(k0) = kids.item(0).and_then(|k| k.dyn_into::<HtmlElement>().ok()) {
                let _ = k0
                    .style()
                    .set_property("visibility", if flat { "hidden" } else { "" });
            }
            if let Some(k1) = kids.item(1).and_then(|k| k.dyn_into::<HtmlElement>().ok()) {
                let _ = k1
                    .style()
                    .set_property("visibility", if flat { "" } else { "hidden" });
            }
            let _ = el
                .style()
                .set_property("--sh", &format!("{:.3}", (bend / 160.0).min(0.55)));
            let _ = el
                .style()
                .set_property("--dim", &format!("{:.3}", (over * 0.12).min(0.45)));
            let mut st_t = clamp((x - 0.45) / 0.5, 0.0, 1.0);
            st_t = st_t * st_t * (3.0 - 2.0 * st_t);
            let fill = if reduced { 0.0 } else { 1.0 - st_t };
            let _ = el.style().set_property("--fill", &format!("{:.3}", fill));
        }

        if let Some(b) = &band_f {
            let bx = -(((st.p * st.w * 2.4 + clock * 24.0) % st.unit_w) + st.unit_w);
            let _ = b
                .style()
                .set_property("transform", &format!("translate3d({:.1}px, 0, 0)", bx));
        }

        if st.visible && !reduced && !is_doc_hidden() && !*sw_f.borrow() {
            if let Some(cb) = raf_ref.borrow().as_ref() {
                let _ = win_f.request_animation_frame(cb.as_ref().unchecked_ref());
            }
        } else {
            st.running = false;
        }
    }));

    let wake = {
        let st_w = Rc::clone(&state);
        let cb_w = Rc::clone(&raf_cb);
        let w_w = win.clone();
        let sw_w = Rc::clone(&swiped_away);
        Rc::new(move || {
            let mut s = st_w.borrow_mut();
            if s.running || !s.visible || is_doc_hidden() || *sw_w.borrow() {
                return;
            }
            s.running = true;
            s.then_ms = w_w.performance().map(|p| p.now()).unwrap_or(0.0);
            if let Some(cb) = cb_w.borrow().as_ref() {
                let _ = w_w.request_animation_frame(cb.as_ref().unchecked_ref());
            }
        })
    };

    let st_io = Rc::clone(&state);
    let wake_io = Rc::clone(&wake);
    observe_intersection(&[sec], "100px", 0.0, handle, move |entries, _| {
        if let Some(e) = entries.first() {
            st_io.borrow_mut().visible = e.is_intersecting();
            wake_io();
        }
    });

    let layout_rz = Rc::clone(&layout);
    let wake_rz = Rc::clone(&wake);
    let ro_cb = Closure::<dyn FnMut()>::new(move || {
        layout_rz();
        wake_rz();
    });
    if let Ok(ro) = ResizeObserver::new(ro_cb.as_ref().unchecked_ref()) {
        ro.observe(&pane);
        handle.push(move || {
            ro.disconnect();
            drop(ro_cb);
        });
    }

    let raf_drop = Rc::clone(&raf_cb);
    handle.push(move || {
        *raf_drop.borrow_mut() = None;
    });
}

#[cfg(not(feature = "ssr"))]
fn init_glass_folder_surfaces(handle: &mut AnimationHandle) {
    let folders = query_all_elements(".gf-root");
    let Some(win) = window() else {
        return;
    };
    const W: f64 = 340.0;
    const H: f64 = 272.0;
    const HEADROOM: f64 = 54.0;

    for folder in folders {
        let Ok(folder_html) = folder.clone().dyn_into::<HtmlElement>() else {
            continue;
        };

        let paint_and_scale = {
            let fh = folder_html.clone();
            let w = win.clone();
            Rc::new(move || {
                let parent_w = fh
                    .parent_element()
                    .map(|p| p.client_width() as f64)
                    .unwrap_or(340.0);
                let data_w = fh
                    .get_attribute("data-width")
                    .and_then(|s| s.parse::<f64>().ok())
                    .unwrap_or(480.0);
                let effective_w = data_w.min(parent_w - 8.0).max(250.0);
                let k = effective_w / W;

                let _ = fh
                    .style()
                    .set_property("width", &format!("{:.1}px", effective_w));
                let _ = fh
                    .style()
                    .set_property("height", &format!("{:.1}px", (H + HEADROOM) * k));

                if let Ok(Some(stage)) = fh.query_selector(".gf-stage") {
                    let st_html: HtmlElement = stage.unchecked_into();
                    let _ = st_html.style().set_property(
                        "transform",
                        &format!("translateY({:.1}px) scale({:.4})", HEADROOM * k, k),
                    );
                }

                if let Ok(Some(canvas_el)) = fh.query_selector("canvas.gf-art") {
                    if let Ok(canvas) = canvas_el.dyn_into::<HtmlCanvasElement>() {
                        if canvas.get_attribute("data-ready").is_none() {
                            let art_key = fh
                                .get_attribute("data-art")
                                .unwrap_or_else(|| "aurora".into());
                            let seed = fh
                                .get_attribute("data-seed")
                                .and_then(|s| s.parse::<u32>().ok())
                                .unwrap_or(3);
                            let dpr = w.device_pixel_ratio().clamp(1.0, 1.5) * k;
                            let pw = ((W + 24.0) * dpr).round().max(120.0) as usize;
                            let ph = ((H + 24.0) * dpr).round().max(90.0) as usize;
                            canvas.set_width(pw as u32);
                            canvas.set_height(ph as u32);

                            let pixels = glass_folder_art::generate_rgba(pw, ph, &art_key, seed);
                            if let Ok(Some(ctx)) = canvas.get_context("2d").map(|c| {
                                c.and_then(|o| o.dyn_into::<CanvasRenderingContext2d>().ok())
                            }) {
                                let clamped = wasm_bindgen::Clamped(pixels.as_slice());
                                if let Ok(img_data) = ImageData::new_with_u8_clamped_array_and_sh(
                                    clamped, pw as u32, ph as u32,
                                ) {
                                    let _ = ctx.put_image_data(&img_data, 0.0, 0.0);
                                    let _ = canvas.set_attribute("data-ready", "true");
                                }
                            }
                        }
                    }
                }
            })
        };

        paint_and_scale();
        let win_target: web_sys::EventTarget = win.clone().into();
        let ps_rz = Rc::clone(&paint_and_scale);
        add_listener(&win_target, "resize", true, handle, move |_| {
            ps_rz();
        });

        let visible = Rc::new(RefCell::new(true));
        let vis_io = Rc::clone(&visible);
        observe_intersection(
            std::slice::from_ref(&folder),
            "0px",
            0.0,
            handle,
            move |entries, _| {
                for e in entries {
                    let target = e.target();
                    if e.is_intersecting() {
                        *vis_io.borrow_mut() = true;
                        let _ = target.remove_attribute("data-offscreen");
                        let _ = target.set_attribute("data-entered", "true");
                    } else {
                        *vis_io.borrow_mut() = false;
                        let _ = target.set_attribute("data-offscreen", "true");
                    }
                }
            },
        );

        let f_target: web_sys::EventTarget = folder.clone().into();
        let fh_move = folder_html.clone();
        let vis_move = Rc::clone(&visible);
        add_pointer_listener(&f_target, "pointermove", true, handle, move |e| {
            if e.pointer_type() == "touch" || !*vis_move.borrow() || is_doc_hidden() {
                return;
            }
            let r = fh_move.get_bounding_client_rect();
            if r.width() > 0.0 && r.height() > 0.0 {
                let px = ((e.client_x() as f64 - r.left()) / r.width()) * 2.0 - 1.0;
                let py = ((e.client_y() as f64 - r.top()) / r.height()) * 2.0 - 1.0;
                let _ = fh_move
                    .style()
                    .set_property("--gf-px", &format!("{:.3}", px));
                let _ = fh_move
                    .style()
                    .set_property("--gf-py", &format!("{:.3}", py));
            }
        });

        let fh_leave = folder_html;
        add_pointer_listener(&f_target, "pointerleave", true, handle, move |_| {
            let _ = fh_leave.style().set_property("--gf-px", "0");
            let _ = fh_leave.style().set_property("--gf-py", "0");
        });
    }
}

#[cfg(not(feature = "ssr"))]
struct CharacterWebGl {
    gl: WebGlRenderingContext,
    tex: WebGlTexture,
    width: i32,
    height: i32,
}

#[cfg(not(feature = "ssr"))]
impl CharacterWebGl {
    fn new(canvas: &HtmlCanvasElement) -> Option<Self> {
        let ctx_opts = js_sys::Object::new();
        let _ = js_sys::Reflect::set(&ctx_opts, &"alpha".into(), &JsValue::TRUE);
        let _ = js_sys::Reflect::set(&ctx_opts, &"antialias".into(), &JsValue::TRUE);
        let _ = js_sys::Reflect::set(&ctx_opts, &"premultipliedAlpha".into(), &JsValue::TRUE);

        let gl_obj = canvas
            .get_context_with_context_options("webgl", &ctx_opts)
            .ok()
            .flatten()?;
        let gl: WebGlRenderingContext = gl_obj.dyn_into().ok()?;

        let vs_src = r#"
            attribute vec2 a_pos;
            varying vec2 v_uv;
            void main() {
                v_uv = a_pos * 0.5 + 0.5;
                v_uv.y = 1.0 - v_uv.y;
                gl_Position = vec4(a_pos, 0.0, 1.0);
            }
        "#;

        let fs_src = r#"
            precision mediump float;
            uniform sampler2D u_tex;
            varying vec2 v_uv;
            void main() {
                // Isolate centered character + orbital ring from left side of 1920x1080 video
                vec2 srcUv = vec2(mix(0.0208, 0.4479, v_uv.x), v_uv.y);
                vec4 src = texture2D(u_tex, srcUv);
                float r = src.r;
                float g = src.g;
                float b = src.b;
                float lum = 0.299 * r + 0.587 * g + 0.114 * b;
                float warmth = r - b;

                float floorRegion = smoothstep(0.84, 0.90, v_uv.y);
                float bgCutoff = mix(0.115, 0.22, floorRegion);
                float bgMask = 1.0 - smoothstep(bgCutoff, bgCutoff + 0.08, lum);

                vec2 torsoDiff = vec2((v_uv.x - 0.52) / 0.085, (v_uv.y - 0.47) / 0.06);
                float torsoProtect = smoothstep(0.75, 1.25, dot(torsoDiff, torsoDiff));

                float notFloor = 1.0 - smoothstep(0.83, 0.89, v_uv.y);
                float circleMask = smoothstep(0.22, 0.265, warmth)
                    * smoothstep(0.14, 0.21, lum)
                    * (1.0 - smoothstep(0.35, 0.40, lum))
                    * (1.0 - smoothstep(0.50, 0.56, r))
                    * notFloor
                    * torsoProtect;

                float scale = clamp(lum / 0.33, 0.45, 1.25);
                vec3 tealCol = vec3(0.090 * 1.15, 0.420 * 0.88, 0.357 * 0.90) * scale;
                vec3 col = vec3(r, g, b);
                vec3 bgCharcoal = vec3(0.125, 0.145, 0.133);

                col = mix(col, bgCharcoal, bgMask * 0.95);
                col = mix(col, tealCol, circleMask * 0.95);

                if (floorRegion > 0.01 && warmth > 0.08) {
                    float floorTint = floorRegion
                        * smoothstep(0.08, 0.24, warmth)
                        * (1.0 - smoothstep(0.32, 0.48, lum));
                    col = mix(col, vec3(0.09, 0.30, 0.26), floorTint * 0.85);
                }

                vec2 edgeDist = (v_uv - vec2(0.50, 0.49)) * vec2(1.06, 0.98);
                float outerFade = 1.0 - smoothstep(0.34, 0.50, length(edgeDist));
                float alpha = clamp(max(1.0 - bgMask * 0.92, outerFade * 0.95), 0.0, 1.0);
                float edgeMask = 1.0 - smoothstep(0.45, 0.52, length((v_uv - 0.5) * vec2(1.0, 0.96)));
                alpha *= edgeMask;

                gl_FragColor = vec4(col * alpha, alpha);
            }
        "#;

        let compile = |kind: u32, src: &str| -> Option<WebGlShader> {
            let shader = gl.create_shader(kind)?;
            gl.shader_source(&shader, src);
            gl.compile_shader(&shader);
            let ok = gl
                .get_shader_parameter(&shader, WebGlRenderingContext::COMPILE_STATUS)
                .as_bool()
                .unwrap_or(false);
            if ok {
                Some(shader)
            } else {
                None
            }
        };

        let vs = compile(WebGlRenderingContext::VERTEX_SHADER, vs_src)?;
        let fs = compile(WebGlRenderingContext::FRAGMENT_SHADER, fs_src)?;
        let prog: WebGlProgram = gl.create_program()?;
        gl.attach_shader(&prog, &vs);
        gl.attach_shader(&prog, &fs);
        gl.link_program(&prog);
        if !gl
            .get_program_parameter(&prog, WebGlRenderingContext::LINK_STATUS)
            .as_bool()
            .unwrap_or(false)
        {
            return None;
        }
        gl.use_program(Some(&prog));

        let buf: WebGlBuffer = gl.create_buffer()?;
        gl.bind_buffer(WebGlRenderingContext::ARRAY_BUFFER, Some(&buf));
        let verts: [f32; 12] = [
            -1.0, -1.0, 1.0, -1.0, -1.0, 1.0, -1.0, 1.0, 1.0, -1.0, 1.0, 1.0,
        ];
        unsafe {
            let view = js_sys::Float32Array::view(&verts);
            gl.buffer_data_with_array_buffer_view(
                WebGlRenderingContext::ARRAY_BUFFER,
                &view,
                WebGlRenderingContext::STATIC_DRAW,
            );
        }

        let loc = gl.get_attrib_location(&prog, "a_pos") as u32;
        gl.enable_vertex_attrib_array(loc);
        gl.vertex_attrib_pointer_with_i32(loc, 2, WebGlRenderingContext::FLOAT, false, 0, 0);

        let tex = gl.create_texture()?;
        gl.bind_texture(WebGlRenderingContext::TEXTURE_2D, Some(&tex));
        gl.tex_parameteri(
            WebGlRenderingContext::TEXTURE_2D,
            WebGlRenderingContext::TEXTURE_WRAP_S,
            WebGlRenderingContext::CLAMP_TO_EDGE as i32,
        );
        gl.tex_parameteri(
            WebGlRenderingContext::TEXTURE_2D,
            WebGlRenderingContext::TEXTURE_WRAP_T,
            WebGlRenderingContext::CLAMP_TO_EDGE as i32,
        );
        gl.tex_parameteri(
            WebGlRenderingContext::TEXTURE_2D,
            WebGlRenderingContext::TEXTURE_MIN_FILTER,
            WebGlRenderingContext::LINEAR as i32,
        );
        gl.tex_parameteri(
            WebGlRenderingContext::TEXTURE_2D,
            WebGlRenderingContext::TEXTURE_MAG_FILTER,
            WebGlRenderingContext::LINEAR as i32,
        );

        Some(Self {
            gl,
            tex,
            width: canvas.width() as i32,
            height: canvas.height() as i32,
        })
    }

    fn draw_video(&self, video: &HtmlVideoElement) {
        if video.ready_state() < 2 {
            return;
        }
        self.gl.viewport(0, 0, self.width, self.height);
        self.gl.clear_color(0.0, 0.0, 0.0, 0.0);
        self.gl.clear(WebGlRenderingContext::COLOR_BUFFER_BIT);
        self.gl
            .bind_texture(WebGlRenderingContext::TEXTURE_2D, Some(&self.tex));
        let _ = self.gl.tex_image_2d_with_u32_and_u32_and_video(
            WebGlRenderingContext::TEXTURE_2D,
            0,
            WebGlRenderingContext::RGBA as i32,
            WebGlRenderingContext::RGBA,
            WebGlRenderingContext::UNSIGNED_BYTE,
            video,
        );
        self.gl.draw_arrays(WebGlRenderingContext::TRIANGLES, 0, 6);
    }
}

#[cfg(not(feature = "ssr"))]
fn init_character_360_spin(handle: &mut AnimationHandle, swiped_away: Rc<RefCell<bool>>) {
    let Some(doc) = document() else {
        return;
    };
    let Some(win) = window() else {
        return;
    };
    let (Some(section), Some(video_el), Some(canvas_el)) = (
        doc.get_element_by_id("who-am-i"),
        doc.get_element_by_id("who-character-video")
            .and_then(|e| e.dyn_into::<HtmlVideoElement>().ok()),
        doc.get_element_by_id("who-character-canvas")
            .and_then(|e| e.dyn_into::<HtmlCanvasElement>().ok()),
    ) else {
        return;
    };
    let Ok(Some(runway)) = section.query_selector(".who-scroll-runway") else {
        return;
    };

    let gl_renderer = Rc::new(CharacterWebGl::new(&canvas_el));
    if gl_renderer.is_none() {
        if let Some(parent) = canvas_el.parent_element() {
            let _ = parent.class_list().add_1("is-video-fallback");
        }
    }

    let reduced = prefers_reduced_motion();
    struct SpinState {
        visible: bool,
        raf_pending: bool,
        target_p: f64,
        current_p: f64,
        desired_seek: f64,
        pending_seek: bool,
    }
    let st = Rc::new(RefCell::new(SpinState {
        visible: false,
        raf_pending: false,
        target_p: 0.0,
        current_p: 0.0,
        desired_seek: 0.0,
        pending_seek: false,
    }));

    let apply_seek = {
        let st_s = Rc::clone(&st);
        let vid_s = video_el.clone();
        Rc::new(move |time_sec: f64| {
            let mut s = st_s.borrow_mut();
            s.desired_seek = time_sec;
            if vid_s.ready_state() < 1 {
                return;
            }
            if vid_s.seeking() {
                s.pending_seek = true;
                return;
            }
            if (vid_s.current_time() - time_sec).abs() > 0.01 {
                s.pending_seek = false;
                vid_s.set_current_time(time_sec);
            }
        })
    };

    let compute_progress = {
        let runway_c = runway.clone();
        let win_c = win.clone();
        let doc_c = doc.clone();
        Rc::new(move || {
            let rect = runway_c.get_bounding_client_rect();
            let sticky_top = doc_c
                .query_selector("header")
                .ok()
                .flatten()
                .and_then(|h| h.dyn_into::<HtmlElement>().ok())
                .map(|h| h.offset_height() as f64)
                .unwrap_or(68.0);
            let vh = win_c
                .inner_height()
                .ok()
                .and_then(|v| v.as_f64())
                .unwrap_or(900.0);
            let total_travel = (rect.height() - (vh - sticky_top)).max(1.0);
            clamp((sticky_top - rect.top()) / total_travel, 0.0, 1.0)
        })
    };

    let vid_target: web_sys::EventTarget = video_el.clone().into();
    let gl_seeked = Rc::clone(&gl_renderer);
    let vid_seeked = video_el.clone();
    let st_seeked = Rc::clone(&st);
    let apply_seeked = Rc::clone(&apply_seek);
    add_listener(&vid_target, "seeked", true, handle, move |_| {
        if let Some(r) = gl_seeked.as_ref() {
            r.draw_video(&vid_seeked);
        }
        let next = {
            let mut s = st_seeked.borrow_mut();
            if s.pending_seek {
                s.pending_seek = false;
                Some(s.desired_seek)
            } else {
                None
            }
        };
        if let Some(t) = next {
            apply_seeked(t);
        }
    });

    for ev_name in ["loadeddata", "canplay"] {
        let gl_ld = Rc::clone(&gl_renderer);
        let vid_ld = video_el.clone();
        add_listener(&vid_target, ev_name, true, handle, move |_| {
            if vid_ld.current_time() == 0.0 {
                vid_ld.set_current_time(0.001);
            }
            if let Some(r) = gl_ld.as_ref() {
                r.draw_video(&vid_ld);
            }
        });
    }

    let raf_cb: RafCallback = Rc::new(RefCell::new(None));
    let raf_ref = Rc::clone(&raf_cb);
    let st_tick = Rc::clone(&st);
    let cp_tick = Rc::clone(&compute_progress);
    let as_tick = Rc::clone(&apply_seek);
    let gl_tick = Rc::clone(&gl_renderer);
    let vid_tick = video_el.clone();
    let win_tick = win.clone();
    let sw_tick = Rc::clone(&swiped_away);

    *raf_cb.borrow_mut() = Some(Closure::new(move || {
        {
            let mut s = st_tick.borrow_mut();
            s.raf_pending = false;
            if is_doc_hidden() || *sw_tick.borrow() || !s.visible {
                return;
            }
            s.target_p = if reduced { 0.0 } else { cp_tick() };
            let diff = s.target_p - s.current_p;
            s.current_p = if diff.abs() < 0.0012 {
                s.target_p
            } else {
                s.current_p + diff * 0.24
            };
        }

        let (cur_p, target_p) = {
            let s = st_tick.borrow();
            (s.current_p, s.target_p)
        };
        let dur = vid_tick.duration();
        let dur_safe = if dur.is_finite() && dur > 0.0 {
            dur
        } else {
            5.0
        };
        as_tick(clamp(cur_p, 0.0, 0.996) * dur_safe);
        if let Some(r) = gl_tick.as_ref() {
            r.draw_video(&vid_tick);
        }

        if (target_p - cur_p).abs() >= 0.0012 {
            st_tick.borrow_mut().raf_pending = true;
            if let Some(cb) = raf_ref.borrow().as_ref() {
                let _ = win_tick.request_animation_frame(cb.as_ref().unchecked_ref());
            }
        }
    }));

    let request_tick = {
        let st_rt = Rc::clone(&st);
        let raf_rt = Rc::clone(&raf_cb);
        let gl_rt = Rc::clone(&gl_renderer);
        let vid_rt = video_el.clone();
        let win_rt = win.clone();
        let sw_rt = Rc::clone(&swiped_away);
        Rc::new(move || {
            if reduced {
                if let Some(r) = gl_rt.as_ref() {
                    r.draw_video(&vid_rt);
                }
                return;
            }
            let mut s = st_rt.borrow_mut();
            if !s.visible || is_doc_hidden() || *sw_rt.borrow() || s.raf_pending {
                return;
            }
            s.raf_pending = true;
            if let Some(cb) = raf_rt.borrow().as_ref() {
                let _ = win_rt.request_animation_frame(cb.as_ref().unchecked_ref());
            }
        })
    };

    let st_io = Rc::clone(&st);
    let cp_io = Rc::clone(&compute_progress);
    let as_io = Rc::clone(&apply_seek);
    let gl_io = Rc::clone(&gl_renderer);
    let vid_io = video_el;
    let rt_io = Rc::clone(&request_tick);
    observe_intersection(&[section], "180px 0px", 0.0, handle, move |entries, _| {
        if let Some(e) = entries.first() {
            let vis = e.is_intersecting();
            {
                let mut s = st_io.borrow_mut();
                s.visible = vis;
                if vis {
                    let p = cp_io();
                    s.target_p = p;
                    s.current_p = p;
                }
            }
            if vis {
                if vid_io.ready_state() >= 2 {
                    let dur = vid_io.duration();
                    let dur_safe = if dur.is_finite() && dur > 0.0 {
                        dur
                    } else {
                        5.0
                    };
                    let cur_p = st_io.borrow().current_p;
                    as_io(clamp(cur_p, 0.0, 0.996) * dur_safe);
                    if let Some(r) = gl_io.as_ref() {
                        r.draw_video(&vid_io);
                    }
                }
                rt_io();
            }
        }
    });

    let win_target: web_sys::EventTarget = win.into();
    let rt_sc = Rc::clone(&request_tick);
    add_listener(&win_target, "scroll", true, handle, move |_| rt_sc());
    let rt_rz = Rc::clone(&request_tick);
    add_listener(&win_target, "resize", true, handle, move |_| rt_rz());

    let raf_drop = Rc::clone(&raf_cb);
    handle.push(move || {
        *raf_drop.borrow_mut() = None;
    });
}
