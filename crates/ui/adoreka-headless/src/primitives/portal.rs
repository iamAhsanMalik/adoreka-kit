//! Declarative portal primitives rendering children at a separate tree location.

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};

use dioxus::prelude::*;
use dioxus_vdom::{provide_root_context, use_drop};

static NEXT_PORTAL_ID: AtomicUsize = AtomicUsize::new(1);

/// Opaque identifier pairing a [`PortalIn`] source with a [`PortalOut`] target.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PortalId(usize);

impl PortalId {
    /// Returns the numeric identifier value.
    pub const fn as_usize(self) -> usize {
        self.0
    }
}

#[derive(Clone, Copy, PartialEq)]
struct PortalCtx {
    portals: Signal<HashMap<usize, Signal<Element>>>,
}

/// Allocates a new [`PortalId`] registered in root context and cleaned up on unmount.
pub fn use_portal() -> PortalId {
    let (sig, id) = use_hook(|| {
        let id = NEXT_PORTAL_ID.fetch_add(1, Ordering::Relaxed);
        let mut ctx = try_consume_context::<PortalCtx>().unwrap_or_else(|| {
            let portals = Signal::new_in_scope(HashMap::new(), ScopeId::ROOT);
            provide_root_context(PortalCtx { portals })
        });
        let sig = Signal::new_in_scope(VNode::empty(), ScopeId::ROOT);
        if let Ok(mut map) = ctx.portals.try_write() {
            map.insert(id, sig);
        }
        (sig, PortalId(id))
    });

    use_drop(move || {
        if let Some(mut ctx) = try_consume_context::<PortalCtx>()
            && let Ok(mut map) = ctx.portals.try_write()
        {
            map.remove(&id.0);
        }
        if sig.try_peek().is_ok() {
            sig.manually_drop();
        }
    });

    id
}

/// Props for [`PortalIn`].
#[derive(Props, Clone, PartialEq)]
pub struct PortalInProps {
    /// Destination portal handle returned by [`use_portal`].
    pub portal: PortalId,
    /// Children rendered at the paired [`PortalOut`].
    pub children: Element,
}

/// Sends `children` into the registered [`PortalOut`] host without emitting local markup.
#[component]
pub fn PortalIn(props: PortalInProps) -> Element {
    let portal_id = props.portal.0;
    let children = props.children.clone();
    let ctx = try_use_context::<PortalCtx>();
    let mut last_portal = use_hook(|| CopyValue::new(portal_id));

    let prev_id = last_portal.try_peek().ok().map_or(portal_id, |v| *v);
    if prev_id != portal_id {
        if let Some(mut prev_slot) =
            ctx.and_then(|c| c.portals.try_peek().ok().and_then(|m| m.get(&prev_id).copied()))
            && let Ok(mut slot) = prev_slot.try_write()
        {
            *slot = VNode::empty();
        }
        if let Ok(mut last) = last_portal.try_write() {
            *last = portal_id;
        }
    }
    if let Some(mut slot_sig) =
        ctx.and_then(|c| c.portals.try_peek().ok().and_then(|m| m.get(&portal_id).copied()))
        && let Ok(mut slot) = slot_sig.try_write()
    {
        *slot = children;
    }

    use_drop(move || {
        let Some(prev_id) = last_portal.try_peek().ok().map(|v| *v) else {
            return;
        };
        if let Some(mut slot_sig) = try_consume_context::<PortalCtx>()
            .and_then(|ctx| ctx.portals.try_peek().ok().and_then(|m| m.get(&prev_id).copied()))
            && let Ok(mut slot) = slot_sig.try_write()
        {
            *slot = VNode::empty();
        }
    });
    rsx! {}
}

/// Props for [`PortalOut`].
#[derive(Props, Clone, PartialEq)]
pub struct PortalOutProps {
    /// Source portal handle returned by [`use_portal`].
    pub portal: PortalId,
}

/// Renders the element currently sent to `portal` by a matching [`PortalIn`].
#[component]
pub fn PortalOut(props: PortalOutProps) -> Element {
    let slot = try_use_context::<PortalCtx>()
        .and_then(|ctx| ctx.portals.try_read().ok().and_then(|m| m.get(&props.portal.0).copied()));
    match slot {
        Some(slot) => match slot.try_read() {
            Ok(el) => el.clone(),
            Err(_) => rsx! {},
        },
        None => rsx! {},
    }
}
