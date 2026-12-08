pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct DubbingTargetV1DubbingProjectProjectIdLanguageLanguageIdTranscriptRegeneratePost {}

impl DubbingTargetV1DubbingProjectProjectIdLanguageLanguageIdTranscriptRegeneratePost {
    pub fn builder(
    ) -> DubbingTargetV1DubbingProjectProjectIdLanguageLanguageIdTranscriptRegeneratePostBuilder
    {
        <DubbingTargetV1DubbingProjectProjectIdLanguageLanguageIdTranscriptRegeneratePostBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DubbingTargetV1DubbingProjectProjectIdLanguageLanguageIdTranscriptRegeneratePostBuilder
{}

impl DubbingTargetV1DubbingProjectProjectIdLanguageLanguageIdTranscriptRegeneratePostBuilder {
    /// Consumes the builder and constructs a [`DubbingTargetV1DubbingProjectProjectIdLanguageLanguageIdTranscriptRegeneratePost`].
    pub fn build(
        self,
    ) -> Result<
        DubbingTargetV1DubbingProjectProjectIdLanguageLanguageIdTranscriptRegeneratePost,
        BuildError,
    > {
        Ok(DubbingTargetV1DubbingProjectProjectIdLanguageLanguageIdTranscriptRegeneratePost {})
    }
}
