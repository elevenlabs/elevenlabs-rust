pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct UpdateStateToolErrorModelInput {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<DubbingErrorPayloadMessageType>,
    #[serde(default)]
    pub error: String,
}

impl UpdateStateToolErrorModelInput {
    pub fn builder() -> UpdateStateToolErrorModelInputBuilder {
        <UpdateStateToolErrorModelInputBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateStateToolErrorModelInputBuilder {
    status: Option<DubbingErrorPayloadMessageType>,
    error: Option<String>,
}

impl UpdateStateToolErrorModelInputBuilder {
    pub fn status(mut self, value: DubbingErrorPayloadMessageType) -> Self {
        self.status = Some(value);
        self
    }

    pub fn error(mut self, value: impl Into<String>) -> Self {
        self.error = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdateStateToolErrorModelInput`].
    /// This method will fail if any of the following fields are not set:
    /// - [`error`](UpdateStateToolErrorModelInputBuilder::error)
    pub fn build(self) -> Result<UpdateStateToolErrorModelInput, BuildError> {
        Ok(UpdateStateToolErrorModelInput {
            status: self.status,
            error: self
                .error
                .ok_or_else(|| BuildError::missing_field("error"))?,
        })
    }
}
