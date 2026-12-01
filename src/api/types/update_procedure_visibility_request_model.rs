pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UpdateProcedureVisibilityRequestModel {
    /// The condition that controls if the procedure is visible to the agent in its procedure menu. Null clears it, so the procedure is always visible.
    pub visibility: Option<ProcedureVisibilityInput>,
}

impl UpdateProcedureVisibilityRequestModel {
    pub fn builder() -> UpdateProcedureVisibilityRequestModelBuilder {
        <UpdateProcedureVisibilityRequestModelBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateProcedureVisibilityRequestModelBuilder {
    visibility: Option<ProcedureVisibilityInput>,
}

impl UpdateProcedureVisibilityRequestModelBuilder {
    pub fn visibility(mut self, value: ProcedureVisibilityInput) -> Self {
        self.visibility = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateProcedureVisibilityRequestModel`].
    pub fn build(self) -> Result<UpdateProcedureVisibilityRequestModel, BuildError> {
        Ok(UpdateProcedureVisibilityRequestModel {
            visibility: self.visibility,
        })
    }
}
