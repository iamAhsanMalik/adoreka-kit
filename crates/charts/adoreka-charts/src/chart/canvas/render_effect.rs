//! `wasm32` `Canvas2D` dirty-checked render effect and `ResizeObserver` wiring for `chart::Canvas`.

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use adoreka_charts_core::SceneIr;
use dioxus::prelude::*;
use wasm_bindgen::JsCast;

use crate::chart::canvas2d::{Path2dCache, canvas_client_size, draw_scene_to_canvas2d};
use crate::chart::context::ChartContext;
use crate::chart::resize_observer::{RafClosureSlot, ResizeObserverGuard};
use crate::chart::theme_bus;

type CanvasDrawKey = (Weak<SceneIr>, bool, u32, Option<(i32, i32)>, u16);

fn draw_canvas_if_dirty(
    canvas_id: &str,
    scene: &Rc<SceneIr>,
    dim_marks: bool,
    theme_tick: u32,
    client_sz: Option<(i32, i32)>,
    draw_key: &RefCell<Option<CanvasDrawKey>>,
    cache: &RefCell<Path2dCache>,
) {
    let weak = Rc::downgrade(scene);
    let dpr_q = web_sys::window()
        .map_or(100, |w| (w.device_pixel_ratio().clamp(1.0, 4.0) * 100.0).round() as u16);
    let already = draw_key.borrow().as_ref().is_some_and(|(w, d, t, sz, dq)| {
        Weak::ptr_eq(w, &weak)
            && *d == dim_marks
            && *t == theme_tick
            && *sz == client_sz
            && *dq == dpr_q
    });
    if already {
        return;
    }
    let mut cache_mut = cache.borrow_mut();
    if draw_scene_to_canvas2d(canvas_id, scene, dim_marks, theme_tick, client_sz, &mut cache_mut) {
        *draw_key.borrow_mut() = Some((weak, dim_marks, theme_tick, client_sz, dpr_q));
    }
}

#[derive(Clone)]
pub(super) struct CanvasRenderHandles {
    path_cache: Rc<RefCell<Path2dCache>>,
    last_draw: Rc<RefCell<Option<CanvasDrawKey>>>,
    theme_tick: Signal<u32>,
}

impl CanvasRenderHandles {
    pub(super) fn draw_initial(&self, canvas_id: &str, ctx: &ChartContext) {
        let sc = Rc::clone(&ctx.scene.peek());
        let dim = ctx.has_valid_selection();
        let tick = *self.theme_tick.peek();
        let client_sz = canvas_client_size(canvas_id);
        draw_canvas_if_dirty(
            canvas_id,
            &sc,
            dim,
            tick,
            client_sz,
            &self.last_draw,
            &self.path_cache,
        );
    }
}

fn attach_canvas_resize_observer(
    cid_eff: &str,
    mut size_tick: Signal<u32>,
    cached_client_sz: &Rc<Cell<Option<(i32, i32)>>>,
) -> Option<ResizeObserverGuard> {
    let win = web_sys::window()?;
    let doc = win.document()?;
    let el = doc.get_element_by_id(cid_eff)?;
    let init_sz = (el.client_width(), el.client_height());
    if init_sz.0 > 0 && init_sz.1 > 0 {
        cached_client_sz.set(Some(init_sz));
    }
    let prev_sz = Rc::new(Cell::new(init_sz));
    let pending_sz = Rc::new(Cell::new(None::<(i32, i32)>));
    let raf_id = Rc::new(Cell::new(None::<i32>));
    let raf_cb_slot: RafClosureSlot = Rc::new(RefCell::new(None));

    let prev_flush = Rc::clone(&prev_sz);
    let pending_flush = Rc::clone(&pending_sz);
    let raf_id_flush = Rc::clone(&raf_id);
    let cached_cb = Rc::clone(cached_client_sz);
    let raf_closure = wasm_bindgen::closure::Closure::<dyn FnMut()>::new(move || {
        raf_id_flush.set(None);
        if let Some(cur) = pending_flush.take()
            && cur != prev_flush.get()
        {
            prev_flush.set(cur);
            cached_cb.set((cur.0 > 0 && cur.1 > 0).then_some(cur));
            if let Ok(mut tick) = size_tick.try_write() {
                *tick = tick.wrapping_add(1);
            }
        }
    });
    *raf_cb_slot.borrow_mut() = Some(raf_closure);

    let prev_obs = Rc::clone(&prev_sz);
    let pending_obs = Rc::clone(&pending_sz);
    let raf_id_obs = Rc::clone(&raf_id);
    let raf_cb_obs = Rc::clone(&raf_cb_slot);
    let cb =
        wasm_bindgen::closure::Closure::<dyn FnMut(js_sys::Array, web_sys::ResizeObserver)>::new(
            move |entries: js_sys::Array, _obs: web_sys::ResizeObserver| {
                if let Ok(first) = entries.get(0).dyn_into::<web_sys::ResizeObserverEntry>() {
                    let r = first.content_rect();
                    let cur = (r.width().round() as i32, r.height().round() as i32);
                    if cur == prev_obs.get() && pending_obs.get().is_none() {
                        return;
                    }
                    pending_obs.set(Some(cur));
                    if raf_id_obs.get().is_none()
                        && let Some(win) = web_sys::window()
                        && let Some(cb_ref) = raf_cb_obs.borrow().as_ref()
                        && let Ok(id) = win.request_animation_frame(cb_ref.as_ref().unchecked_ref())
                    {
                        raf_id_obs.set(Some(id));
                    }
                }
            },
        );
    let obs = web_sys::ResizeObserver::new(cb.as_ref().unchecked_ref()).ok()?;
    obs.observe(&el);
    Some(ResizeObserverGuard::new(obs, cb, raf_id, raf_cb_slot))
}

pub(super) fn use_canvas_render_effect(ctx: &ChartContext) -> CanvasRenderHandles {
    let ctx = *ctx;
    let path_cache = use_hook(|| Rc::new(RefCell::new(Path2dCache::default())));
    let last_draw = use_hook(|| Rc::new(RefCell::new(None::<CanvasDrawKey>)));
    let theme_tick = use_signal(|| 0u32);
    let _theme_guard = use_hook(move || Rc::new(theme_bus::subscribe(theme_tick)));
    let size_tick = use_signal(|| 0u32);
    let ro_guard = use_hook(|| Rc::new(RefCell::new(None::<ResizeObserverGuard>)));
    let cached_client_sz = use_hook(|| Rc::new(Cell::new(None::<(i32, i32)>)));

    let cache = Rc::clone(&path_cache);
    let draw_key = Rc::clone(&last_draw);
    let ro_holder = Rc::clone(&ro_guard);
    let cid_eff = ctx.canvas_element_id();
    use_effect(move || {
        let tick = *theme_tick.read();
        let _sz = *size_tick.read();
        let dim_marks = ctx.has_valid_selection();
        if ctx.active_renderer() == "canvas" {
            if ro_holder.borrow().is_none() {
                *ro_holder.borrow_mut() =
                    attach_canvas_resize_observer(&cid_eff, size_tick, &cached_client_sz);
                theme_bus::observe_ancestors(&cid_eff);
            }
            let sc = Rc::clone(&ctx.scene.read());
            let client_sz = cached_client_sz.get().or_else(|| {
                let sz = canvas_client_size(&cid_eff);
                if sz.is_some() {
                    cached_client_sz.set(sz);
                }
                sz
            });
            draw_canvas_if_dirty(&cid_eff, &sc, dim_marks, tick, client_sz, &draw_key, &cache);
        } else {
            drop(ro_holder.borrow_mut().take());
            cached_client_sz.set(None);
            *draw_key.borrow_mut() = None;
        }
    });

    let ro_drop = Rc::clone(&ro_guard);
    use_drop(move || {
        drop(ro_drop.borrow_mut().take());
    });

    CanvasRenderHandles { path_cache, last_draw, theme_tick }
}
