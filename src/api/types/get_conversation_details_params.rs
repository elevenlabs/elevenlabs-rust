pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetConversationDetailsParams {}

impl GetConversationDetailsParams {
    pub fn builder() -> GetConversationDetailsParamsBuilder {
        <GetConversationDetailsParamsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetConversationDetailsParamsBuilder {}

impl GetConversationDetailsParamsBuilder {
    /// Consumes the builder and constructs a [`GetConversationDetailsParams`].
    pub fn build(self) -> Result<GetConversationDetailsParams, BuildError> {
        Ok(GetConversationDetailsParams {})
    }
}
