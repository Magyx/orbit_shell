use std::{any::Any, cell::RefCell, collections::HashMap, rc::Rc};

use orbit_api::{AnyMsg, SendMsg};
use ui::context::MessageSink;

use crate::module::ModuleId;

#[derive(Default)]
struct Inner {
    current: Option<ModuleId>,
    queues: HashMap<ModuleId, Vec<AnyMsg>>,
}

/// Routes app messages to the module they belong to.
///
/// The engine owns one clone and drains it inside `poll`; orbit keeps another
/// to queue messages from outside the widget tree. `enter`/`leave` bracket the
/// engine calls so the sink knows whose messages it's handling.
#[derive(Clone, Default)]
pub struct OrbitMessageSink(Rc<RefCell<Inner>>);

impl OrbitMessageSink {
    /// Queue a message for a module from outside the widget tree — a dbus
    /// command, a subscription result.
    pub fn push(&self, mid: ModuleId, msg: SendMsg) {
        self.0.borrow_mut().queues.entry(mid).or_default().push(msg);
    }

    /// Drop anything queued for a module that's going away.
    pub fn forget(&self, mid: &ModuleId) {
        self.0.borrow_mut().queues.remove(mid);
    }

    /// Bracket an engine call that belongs to `mid`. The guard clears `current`
    /// on drop so an early return can't leak the attribution into the next
    /// module's poll.
    pub fn enter(&self, mid: ModuleId) -> SinkGuard<'_> {
        self.0.borrow_mut().current = Some(mid);
        SinkGuard(self)
    }
}

pub struct SinkGuard<'a>(&'a OrbitMessageSink);

impl Drop for SinkGuard<'_> {
    fn drop(&mut self) {
        (self.0).0.borrow_mut().current = None;
    }
}

impl MessageSink for OrbitMessageSink {
    fn emit(&mut self, msg: Box<dyn Any>) {
        let mut inner = self.0.borrow_mut();
        let Some(mid) = inner.current else {
            // Outside any enter() bracket there's no owner to attribute to.
            // Dropping is right: the alternative is delivering it to whichever
            // module polls next.
            tracing::warn!("message emitted outside a module bracket; dropping");
            return;
        };
        inner.queues.entry(mid).or_default().push(msg);
    }

    fn drain(&mut self) -> Vec<Box<dyn Any>> {
        let mut inner = self.0.borrow_mut();
        let Some(mid) = inner.current else {
            return Vec::new();
        };
        inner
            .queues
            .remove(&mid)
            .unwrap_or_default()
            .into_iter()
            // `poll` downcasts each element to `AnyMsg`; the producers stored the module's message type.
            .map(|m| Box::new(m) as Box<dyn Any>)
            .collect()
    }
}
