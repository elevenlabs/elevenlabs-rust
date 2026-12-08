pub use crate::prelude::*;

/// Allows the agent to update the conversation state (e.g. dynamic variables)
/// using user-defined expressions.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UpdateStateToolConfigInput {
    /// List of state updates to apply.
    #[serde(default)]
    pub updates: Vec<StateUpdateInput>,
}

impl UpdateStateToolConfigInput {
    pub fn builder() -> UpdateStateToolConfigInputBuilder {
        <UpdateStateToolConfigInputBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateStateToolConfigInputBuilder {
    updates: Option<Vec<StateUpdateInput>>,
}

impl UpdateStateToolConfigInputBuilder {
    pub fn updates(mut self, value: Vec<StateUpdateInput>) -> Self {
        self.updates = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateStateToolConfigInput`].
    /// This method will fail if any of the following fields are not set:
    /// - [`updates`](UpdateStateToolConfigInputBuilder::updates)
    pub fn build(self) -> Result<UpdateStateToolConfigInput, BuildError> {
        Ok(UpdateStateToolConfigInput {
            updates: self
                .updates
                .ok_or_else(|| BuildError::missing_field("updates"))?,
        })
    }
}
