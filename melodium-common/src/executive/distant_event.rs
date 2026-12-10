use core::{any::Any, fmt::Debug};
use std::borrow::Cow;

/// Debug event produced by a distant engine, carried as is by the engine that asked for the distribution.
///
/// The engine does not know the structure of the event, it only holds it and guarantees
/// that the texts it contains are masked before anything else sees it.
pub trait DistantEvent: Debug + Send + Sync + 'static {
    /// Replaces every free text of the event (labels, textual values, messages) by `mask(text)`.
    ///
    /// Identifiers, uuids, timestamps and other structural elements are not texts to mask.
    fn mask_texts(&mut self, mask: &dyn Fn(&str) -> Cow<'_, str>);

    /// Gives the event as `Any`, to get back the concrete type that was injected.
    fn as_any(&self) -> &dyn Any;
}
