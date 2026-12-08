pub use crate::prelude::*;

/// Allows the agent to update the conversation state (e.g. dynamic variables)
/// using user-defined expressions.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UpdateStateToolConfigOutput {
    /// List of state updates to apply.
    #[serde(default)]
    pub updates: Vec<StateUpdateOutput>,
}

impl UpdateStateToolConfigOutput {
    pub fn builder() -> UpdateStateToolConfigOutputBuilder {
        <UpdateStateToolConfigOutputBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateStateToolConfigOutputBuilder {
    updates: Option<Vec<StateUpdateOutput>>,
}

impl UpdateStateToolConfigOutputBuilder {
    pub fn updates(mut self, value: Vec<StateUpdateOutput>) -> Self {
        self.updates = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateStateToolConfigOutput`].
    /// This method will fail if any of the following fields are not set:
    /// - [`updates`](UpdateStateToolConfigOutputBuilder::updates)
    pub fn build(self) -> Result<UpdateStateToolConfigOutput, BuildError> {
        Ok(UpdateStateToolConfigOutput {
            updates: self
                .updates
                .ok_or_else(|| BuildError::missing_field("updates"))?,
        })
    }
}
