pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TranslateFinalTranscript {
    #[serde(default)]
    pub text: String,
    /// The detected language of the segment's speech, as an ISO 639 code (for example `en`, `zh` or `yue`), detected the same way as the realtime speech-to-text `language_code`. Null when the language could not be determined.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language_code: Option<String>,
}

impl TranslateFinalTranscript {
    pub fn builder() -> TranslateFinalTranscriptBuilder {
        <TranslateFinalTranscriptBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TranslateFinalTranscriptBuilder {
    text: Option<String>,
    language_code: Option<String>,
}

impl TranslateFinalTranscriptBuilder {
    pub fn text(mut self, value: impl Into<String>) -> Self {
        self.text = Some(value.into());
        self
    }

    pub fn language_code(mut self, value: impl Into<String>) -> Self {
        self.language_code = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TranslateFinalTranscript`].
    /// This method will fail if any of the following fields are not set:
    /// - [`text`](TranslateFinalTranscriptBuilder::text)
    pub fn build(self) -> Result<TranslateFinalTranscript, BuildError> {
        Ok(TranslateFinalTranscript {
            text: self.text.ok_or_else(|| BuildError::missing_field("text"))?,
            language_code: self.language_code,
        })
    }
}
