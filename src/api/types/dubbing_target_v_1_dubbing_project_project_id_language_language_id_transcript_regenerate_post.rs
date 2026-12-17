pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct DubbingTargetV1DubbingProjectProjectIdLanguageLanguageIdTranscriptRegeneratePost {
    /// Segments to re-dub even though they have not been edited, for a fresh take. Billed like edited segments. Edited segments are re-dubbed either way.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub segment_ids: Option<Vec<String>>,
}

impl DubbingTargetV1DubbingProjectProjectIdLanguageLanguageIdTranscriptRegeneratePost {
    pub fn builder(
    ) -> DubbingTargetV1DubbingProjectProjectIdLanguageLanguageIdTranscriptRegeneratePostBuilder
    {
        <DubbingTargetV1DubbingProjectProjectIdLanguageLanguageIdTranscriptRegeneratePostBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DubbingTargetV1DubbingProjectProjectIdLanguageLanguageIdTranscriptRegeneratePostBuilder {
    segment_ids: Option<Vec<String>>,
}

impl DubbingTargetV1DubbingProjectProjectIdLanguageLanguageIdTranscriptRegeneratePostBuilder {
    pub fn segment_ids(mut self, value: Vec<String>) -> Self {
        self.segment_ids = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`DubbingTargetV1DubbingProjectProjectIdLanguageLanguageIdTranscriptRegeneratePost`].
    pub fn build(
        self,
    ) -> Result<
        DubbingTargetV1DubbingProjectProjectIdLanguageLanguageIdTranscriptRegeneratePost,
        BuildError,
    > {
        Ok(
            DubbingTargetV1DubbingProjectProjectIdLanguageLanguageIdTranscriptRegeneratePost {
                segment_ids: self.segment_ids,
            },
        )
    }
}
