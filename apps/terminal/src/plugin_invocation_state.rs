//! Handoff state for a validated external plugin invocation.

use super::plugin_runtime::PendingPluginInvocation;

#[derive(Default)]
pub(super) struct PluginInvocationState {
    pending: Option<PendingPluginInvocation>,
}

impl PluginInvocationState {
    #[cfg(test)]
    pub(super) fn pending(&self) -> Option<&PendingPluginInvocation> {
        self.pending.as_ref()
    }

    pub(super) fn set_pending(&mut self, invocation: PendingPluginInvocation) {
        self.pending = Some(invocation);
    }

    #[cfg(test)]
    pub(super) fn clear_pending(&mut self) {
        self.pending = None;
    }

    pub(super) fn take_pending(&mut self) -> Option<PendingPluginInvocation> {
        self.pending.take()
    }
}
