pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListNewActivityParams {}

impl ListNewActivityParams {
    pub fn builder() -> ListNewActivityParamsBuilder {
        <ListNewActivityParamsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListNewActivityParamsBuilder {}

impl ListNewActivityParamsBuilder {
    /// Consumes the builder and constructs a [`ListNewActivityParams`].
    pub fn build(self) -> Result<ListNewActivityParams, BuildError> {
        Ok(ListNewActivityParams {})
    }
}
