pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ScribeWarning {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_type: Option<ScribeWarningMessageType>,
    /// Zero-based audio channel index, present on multichannel sessions.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::int::option")]
    pub channel_index: Option<i64>,
    pub warning: String,
}

impl ScribeWarning {
    pub fn builder() -> ScribeWarningBuilder {
        <ScribeWarningBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ScribeWarningBuilder {
    message_type: Option<ScribeWarningMessageType>,
    channel_index: Option<i64>,
    warning: Option<String>,
}

impl ScribeWarningBuilder {
    pub fn message_type(mut self, value: ScribeWarningMessageType) -> Self {
        self.message_type = Some(value);
        self
    }

    pub fn channel_index(mut self, value: i64) -> Self {
        self.channel_index = Some(value);
        self
    }

    pub fn warning(mut self, value: impl Into<String>) -> Self {
        self.warning = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ScribeWarning`].
    /// This method will fail if any of the following fields are not set:
    /// - [`warning`](ScribeWarningBuilder::warning)
    pub fn build(self) -> Result<ScribeWarning, BuildError> {
        Ok(ScribeWarning {
            message_type: self.message_type,
            channel_index: self.channel_index,
            warning: self
                .warning
                .ok_or_else(|| BuildError::missing_field("warning"))?,
        })
    }
}
