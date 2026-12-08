pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AnswerKnowledgeGapParams {}

impl AnswerKnowledgeGapParams {
    pub fn builder() -> AnswerKnowledgeGapParamsBuilder {
        <AnswerKnowledgeGapParamsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AnswerKnowledgeGapParamsBuilder {}

impl AnswerKnowledgeGapParamsBuilder {
    /// Consumes the builder and constructs a [`AnswerKnowledgeGapParams`].
    pub fn build(self) -> Result<AnswerKnowledgeGapParams, BuildError> {
        Ok(AnswerKnowledgeGapParams {})
    }
}
