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
        ctx.portals.write().insert(id, sig);
        (sig, PortalId(id))
    });

    use_drop(move || {
        if let Some(mut ctx) = try_consume_context::<PortalCtx>() {
            ctx.portals.write().remove(&id.0);
        }
        sig.manually_drop();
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
    let mut last_portal = use_signal(|| portal_id);
    use_effect(use_reactive!(|(portal_id, children)| {
        let prev_id = *last_portal.peek();
        if prev_id != portal_id {
            if let Some(mut prev_slot) = try_use_context::<PortalCtx>()
                .and_then(|ctx| ctx.portals.peek().get(&prev_id).copied())
            {
                prev_slot.set(VNode::empty());
            }
            last_portal.set(portal_id);
        }
        if let Some(mut slot) = try_use_context::<PortalCtx>()
            .and_then(|ctx| ctx.portals.peek().get(&portal_id).copied())
        {
            slot.set(children.clone());
        }
    }));
    use_drop(move || {
        let prev_id = *last_portal.peek();
        if let Some(mut slot) = try_consume_context::<PortalCtx>()
            .and_then(|ctx| ctx.portals.peek().get(&prev_id).copied())
        {
            slot.set(VNode::empty());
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
    let node = try_use_context::<PortalCtx>()
        .and_then(|ctx| ctx.portals.read().get(&props.portal.0).copied())
        .map(|slot| slot.read().clone());
    match node {
        Some(children) => rsx! { {children} },
        None => rsx! {},
    }
}
