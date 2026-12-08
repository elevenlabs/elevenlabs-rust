pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AgentResponseMetadataStreamedEvent {
    pub agent_response_metadata_event: AgentResponseMetadataClientEventData,
}

impl AgentResponseMetadataStreamedEvent {
    pub fn builder() -> AgentResponseMetadataStreamedEventBuilder {
        <AgentResponseMetadataStreamedEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AgentResponseMetadataStreamedEventBuilder {
    agent_response_metadata_event: Option<AgentResponseMetadataClientEventData>,
}

impl AgentResponseMetadataStreamedEventBuilder {
    pub fn agent_response_metadata_event(
        mut self,
        value: AgentResponseMetadataClientEventData,
    ) -> Self {
        self.agent_response_metadata_event = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AgentResponseMetadataStreamedEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`agent_response_metadata_event`](AgentResponseMetadataStreamedEventBuilder::agent_response_metadata_event)
    pub fn build(self) -> Result<AgentResponseMetadataStreamedEvent, BuildError> {
        Ok(AgentResponseMetadataStreamedEvent {
            agent_response_metadata_event: self
                .agent_response_metadata_event
                .ok_or_else(|| BuildError::missing_field("agent_response_metadata_event"))?,
        })
    }
}
