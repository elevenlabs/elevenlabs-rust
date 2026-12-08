pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UpdateStateToolSuccessModelOutput {
    pub status: AgentSuccessfulResponseExampleType,
    #[serde(default)]
    pub updates: serde_json::Value,
}

impl UpdateStateToolSuccessModelOutput {
    pub fn builder() -> UpdateStateToolSuccessModelOutputBuilder {
        <UpdateStateToolSuccessModelOutputBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateStateToolSuccessModelOutputBuilder {
    status: Option<AgentSuccessfulResponseExampleType>,
    updates: Option<serde_json::Value>,
}

impl UpdateStateToolSuccessModelOutputBuilder {
    pub fn status(mut self, value: AgentSuccessfulResponseExampleType) -> Self {
        self.status = Some(value);
        self
    }

    pub fn updates(mut self, value: serde_json::Value) -> Self {
        self.updates = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateStateToolSuccessModelOutput`].
    /// This method will fail if any of the following fields are not set:
    /// - [`status`](UpdateStateToolSuccessModelOutputBuilder::status)
    /// - [`updates`](UpdateStateToolSuccessModelOutputBuilder::updates)
    pub fn build(self) -> Result<UpdateStateToolSuccessModelOutput, BuildError> {
        Ok(UpdateStateToolSuccessModelOutput {
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            updates: self
                .updates
                .ok_or_else(|| BuildError::missing_field("updates"))?,
        })
    }
}
