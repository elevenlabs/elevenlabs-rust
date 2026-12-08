pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CommittedTranscriptEntities {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_type: Option<CommittedTranscriptEntitiesMessageType>,
    /// Zero-based audio channel index, present on multichannel sessions.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::int::option")]
    pub channel_index: Option<i64>,
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entities: Option<Vec<EntitiesItem>>,
}

impl CommittedTranscriptEntities {
    pub fn builder() -> CommittedTranscriptEntitiesBuilder {
        <CommittedTranscriptEntitiesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CommittedTranscriptEntitiesBuilder {
    message_type: Option<CommittedTranscriptEntitiesMessageType>,
    channel_index: Option<i64>,
    text: Option<String>,
    entities: Option<Vec<EntitiesItem>>,
}

impl CommittedTranscriptEntitiesBuilder {
    pub fn message_type(mut self, value: CommittedTranscriptEntitiesMessageType) -> Self {
        self.message_type = Some(value);
        self
    }

    pub fn channel_index(mut self, value: i64) -> Self {
        self.channel_index = Some(value);
        self
    }

    pub fn text(mut self, value: impl Into<String>) -> Self {
        self.text = Some(value.into());
        self
    }

    pub fn entities(mut self, value: Vec<EntitiesItem>) -> Self {
        self.entities = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CommittedTranscriptEntities`].
    /// This method will fail if any of the following fields are not set:
    /// - [`text`](CommittedTranscriptEntitiesBuilder::text)
    pub fn build(self) -> Result<CommittedTranscriptEntities, BuildError> {
        Ok(CommittedTranscriptEntities {
            message_type: self.message_type,
            channel_index: self.channel_index,
            text: self.text.ok_or_else(|| BuildError::missing_field("text"))?,
            entities: self.entities,
        })
    }
}
