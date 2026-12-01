pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct AgentSpeaker {
    pub agent_speaker_event: AgentSpeakerEvent,
}

impl AgentSpeaker {
    pub fn builder() -> AgentSpeakerBuilder {
        <AgentSpeakerBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AgentSpeakerBuilder {
    agent_speaker_event: Option<AgentSpeakerEvent>,
}

impl AgentSpeakerBuilder {
    pub fn agent_speaker_event(mut self, value: AgentSpeakerEvent) -> Self {
        self.agent_speaker_event = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AgentSpeaker`].
    /// This method will fail if any of the following fields are not set:
    /// - [`agent_speaker_event`](AgentSpeakerBuilder::agent_speaker_event)
    pub fn build(self) -> Result<AgentSpeaker, BuildError> {
        Ok(AgentSpeaker {
            agent_speaker_event: self
                .agent_speaker_event
                .ok_or_else(|| BuildError::missing_field("agent_speaker_event"))?,
        })
    }
}
