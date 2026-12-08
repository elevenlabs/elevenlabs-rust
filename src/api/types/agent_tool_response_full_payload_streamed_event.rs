pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct AgentToolResponseFullPayloadStreamedEvent {
    pub agent_tool_response_full_payload: AgentToolResponseFullPayloadClientEventData,
}

impl AgentToolResponseFullPayloadStreamedEvent {
    pub fn builder() -> AgentToolResponseFullPayloadStreamedEventBuilder {
        <AgentToolResponseFullPayloadStreamedEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AgentToolResponseFullPayloadStreamedEventBuilder {
    agent_tool_response_full_payload: Option<AgentToolResponseFullPayloadClientEventData>,
}

impl AgentToolResponseFullPayloadStreamedEventBuilder {
    pub fn agent_tool_response_full_payload(
        mut self,
        value: AgentToolResponseFullPayloadClientEventData,
    ) -> Self {
        self.agent_tool_response_full_payload = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AgentToolResponseFullPayloadStreamedEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`agent_tool_response_full_payload`](AgentToolResponseFullPayloadStreamedEventBuilder::agent_tool_response_full_payload)
    pub fn build(self) -> Result<AgentToolResponseFullPayloadStreamedEvent, BuildError> {
        Ok(AgentToolResponseFullPayloadStreamedEvent {
            agent_tool_response_full_payload: self
                .agent_tool_response_full_payload
                .ok_or_else(|| BuildError::missing_field("agent_tool_response_full_payload"))?,
        })
    }
}
