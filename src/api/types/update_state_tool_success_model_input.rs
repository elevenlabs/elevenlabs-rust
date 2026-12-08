pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UpdateStateToolSuccessModelInput {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<AgentSuccessfulResponseExampleType>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updates: Option<serde_json::Value>,
}

impl UpdateStateToolSuccessModelInput {
    pub fn builder() -> UpdateStateToolSuccessModelInputBuilder {
        <UpdateStateToolSuccessModelInputBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateStateToolSuccessModelInputBuilder {
    status: Option<AgentSuccessfulResponseExampleType>,
    updates: Option<serde_json::Value>,
}

impl UpdateStateToolSuccessModelInputBuilder {
    pub fn status(mut self, value: AgentSuccessfulResponseExampleType) -> Self {
        self.status = Some(value);
        self
    }

    pub fn updates(mut self, value: serde_json::Value) -> Self {
        self.updates = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateStateToolSuccessModelInput`].
    pub fn build(self) -> Result<UpdateStateToolSuccessModelInput, BuildError> {
        Ok(UpdateStateToolSuccessModelInput {
            status: self.status,
            updates: self.updates,
        })
    }
}
