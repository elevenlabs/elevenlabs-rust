pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListKnowledgeGapsParams {}

impl ListKnowledgeGapsParams {
    pub fn builder() -> ListKnowledgeGapsParamsBuilder {
        <ListKnowledgeGapsParamsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListKnowledgeGapsParamsBuilder {}

impl ListKnowledgeGapsParamsBuilder {
    /// Consumes the builder and constructs a [`ListKnowledgeGapsParams`].
    pub fn build(self) -> Result<ListKnowledgeGapsParams, BuildError> {
        Ok(ListKnowledgeGapsParams {})
    }
}
