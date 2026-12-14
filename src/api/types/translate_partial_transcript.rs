pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TranslatePartialTranscript {
    #[serde(default)]
    pub text: String,
    /// The language of the speech so far in the current segment. Null until the text is long enough to tell and the same language has been seen on consecutive partials. The final transcript's language_code is authoritative.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language_code: Option<String>,
}

impl TranslatePartialTranscript {
    pub fn builder() -> TranslatePartialTranscriptBuilder {
        <TranslatePartialTranscriptBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TranslatePartialTranscriptBuilder {
    text: Option<String>,
    language_code: Option<String>,
}

impl TranslatePartialTranscriptBuilder {
    pub fn text(mut self, value: impl Into<String>) -> Self {
        self.text = Some(value.into());
        self
    }

    pub fn language_code(mut self, value: impl Into<String>) -> Self {
        self.language_code = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TranslatePartialTranscript`].
    /// This method will fail if any of the following fields are not set:
    /// - [`text`](TranslatePartialTranscriptBuilder::text)
    pub fn build(self) -> Result<TranslatePartialTranscript, BuildError> {
        Ok(TranslatePartialTranscript {
            text: self.text.ok_or_else(|| BuildError::missing_field("text"))?,
            language_code: self.language_code,
        })
    }
}
