pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ContextUsageClientEvent {
    pub context_usage_event: ContextUsageClientEventData,
}

impl ContextUsageClientEvent {
    pub fn builder() -> ContextUsageClientEventBuilder {
        <ContextUsageClientEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ContextUsageClientEventBuilder {
    context_usage_event: Option<ContextUsageClientEventData>,
}

impl ContextUsageClientEventBuilder {
    pub fn context_usage_event(mut self, value: ContextUsageClientEventData) -> Self {
        self.context_usage_event = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ContextUsageClientEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`context_usage_event`](ContextUsageClientEventBuilder::context_usage_event)
    pub fn build(self) -> Result<ContextUsageClientEvent, BuildError> {
        Ok(ContextUsageClientEvent {
            context_usage_event: self
                .context_usage_event
                .ok_or_else(|| BuildError::missing_field("context_usage_event"))?,
        })
    }
}
