pub use crate::prelude::*;

/// How the receptionist should say one word (or phrase) on calls.
///
/// The rule rewrites only what the receptionist *says* -- transcripts, messages
/// and everything written keep the original spelling.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ReceptionPronunciationRule {
    #[serde(default)]
    pub word: StrippedStr,
    #[serde(default)]
    pub pronunciation: StrippedStr,
}

impl ReceptionPronunciationRule {
    pub fn builder() -> ReceptionPronunciationRuleBuilder {
        <ReceptionPronunciationRuleBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ReceptionPronunciationRuleBuilder {
    word: Option<StrippedStr>,
    pronunciation: Option<StrippedStr>,
}

impl ReceptionPronunciationRuleBuilder {
    pub fn word(mut self, value: StrippedStr) -> Self {
        self.word = Some(value);
        self
    }

    pub fn pronunciation(mut self, value: StrippedStr) -> Self {
        self.pronunciation = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ReceptionPronunciationRule`].
    /// This method will fail if any of the following fields are not set:
    /// - [`word`](ReceptionPronunciationRuleBuilder::word)
    /// - [`pronunciation`](ReceptionPronunciationRuleBuilder::pronunciation)
    pub fn build(self) -> Result<ReceptionPronunciationRule, BuildError> {
        Ok(ReceptionPronunciationRule {
            word: self.word.ok_or_else(|| BuildError::missing_field("word"))?,
            pronunciation: self
                .pronunciation
                .ok_or_else(|| BuildError::missing_field("pronunciation"))?,
        })
    }
}
