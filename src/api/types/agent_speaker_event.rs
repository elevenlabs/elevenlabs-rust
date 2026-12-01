pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct AgentSpeakerEvent {
    #[serde(default)]
    pub voice_id: String,
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::int")]
    pub event_id: i64,
}

impl AgentSpeakerEvent {
    pub fn builder() -> AgentSpeakerEventBuilder {
        <AgentSpeakerEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AgentSpeakerEventBuilder {
    voice_id: Option<String>,
    event_id: Option<i64>,
}

impl AgentSpeakerEventBuilder {
    pub fn voice_id(mut self, value: impl Into<String>) -> Self {
        self.voice_id = Some(value.into());
        self
    }

    pub fn event_id(mut self, value: i64) -> Self {
        self.event_id = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AgentSpeakerEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`voice_id`](AgentSpeakerEventBuilder::voice_id)
    /// - [`event_id`](AgentSpeakerEventBuilder::event_id)
    pub fn build(self) -> Result<AgentSpeakerEvent, BuildError> {
        Ok(AgentSpeakerEvent {
            voice_id: self
                .voice_id
                .ok_or_else(|| BuildError::missing_field("voice_id"))?,
            event_id: self
                .event_id
                .ok_or_else(|| BuildError::missing_field("event_id"))?,
        })
    }
}
