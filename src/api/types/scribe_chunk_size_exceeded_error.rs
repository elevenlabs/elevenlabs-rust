pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ScribeChunkSizeExceededError {
    pub message_type: ScribeChunkSizeExceededErrorMessageType,
    pub error: String,
    /// Zero-based audio channel index, present on multichannel sessions.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::int::option")]
    pub channel_index: Option<i64>,
}

impl ScribeChunkSizeExceededError {
    pub fn builder() -> ScribeChunkSizeExceededErrorBuilder {
        <ScribeChunkSizeExceededErrorBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ScribeChunkSizeExceededErrorBuilder {
    message_type: Option<ScribeChunkSizeExceededErrorMessageType>,
    error: Option<String>,
    channel_index: Option<i64>,
}

impl ScribeChunkSizeExceededErrorBuilder {
    pub fn message_type(mut self, value: ScribeChunkSizeExceededErrorMessageType) -> Self {
        self.message_type = Some(value);
        self
    }

    pub fn error(mut self, value: impl Into<String>) -> Self {
        self.error = Some(value.into());
        self
    }

    pub fn channel_index(mut self, value: i64) -> Self {
        self.channel_index = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ScribeChunkSizeExceededError`].
    /// This method will fail if any of the following fields are not set:
    /// - [`message_type`](ScribeChunkSizeExceededErrorBuilder::message_type)
    /// - [`error`](ScribeChunkSizeExceededErrorBuilder::error)
    pub fn build(self) -> Result<ScribeChunkSizeExceededError, BuildError> {
        Ok(ScribeChunkSizeExceededError {
            message_type: self
                .message_type
                .ok_or_else(|| BuildError::missing_field("message_type"))?,
            error: self
                .error
                .ok_or_else(|| BuildError::missing_field("error"))?,
            channel_index: self.channel_index,
        })
    }
}
