pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct EagerEndOfTurn {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_type: Option<EagerEndOfTurnMessageType>,
    /// Zero-based audio channel index, present on multichannel sessions.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::int::option")]
    pub channel_index: Option<i64>,
    pub text: String,
    #[serde(with = "crate::core::number_serializers::float")]
    pub turn_probability: f64,
}

impl EagerEndOfTurn {
    pub fn builder() -> EagerEndOfTurnBuilder {
        <EagerEndOfTurnBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EagerEndOfTurnBuilder {
    message_type: Option<EagerEndOfTurnMessageType>,
    channel_index: Option<i64>,
    text: Option<String>,
    turn_probability: Option<f64>,
}

impl EagerEndOfTurnBuilder {
    pub fn message_type(mut self, value: EagerEndOfTurnMessageType) -> Self {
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

    pub fn turn_probability(mut self, value: f64) -> Self {
        self.turn_probability = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EagerEndOfTurn`].
    /// This method will fail if any of the following fields are not set:
    /// - [`text`](EagerEndOfTurnBuilder::text)
    /// - [`turn_probability`](EagerEndOfTurnBuilder::turn_probability)
    pub fn build(self) -> Result<EagerEndOfTurn, BuildError> {
        Ok(EagerEndOfTurn {
            message_type: self.message_type,
            channel_index: self.channel_index,
            text: self.text.ok_or_else(|| BuildError::missing_field("text"))?,
            turn_probability: self
                .turn_probability
                .ok_or_else(|| BuildError::missing_field("turn_probability"))?,
        })
    }
}
