pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct MarkActivityReadParams {}

impl MarkActivityReadParams {
    pub fn builder() -> MarkActivityReadParamsBuilder {
        <MarkActivityReadParamsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MarkActivityReadParamsBuilder {}

impl MarkActivityReadParamsBuilder {
    /// Consumes the builder and constructs a [`MarkActivityReadParams`].
    pub fn build(self) -> Result<MarkActivityReadParams, BuildError> {
        Ok(MarkActivityReadParams {})
    }
}
