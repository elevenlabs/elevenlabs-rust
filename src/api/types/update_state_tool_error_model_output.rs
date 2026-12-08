pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct UpdateStateToolErrorModelOutput {
    pub status: DubbingErrorPayloadMessageType,
    #[serde(default)]
    pub error: String,
}

impl UpdateStateToolErrorModelOutput {
    pub fn builder() -> UpdateStateToolErrorModelOutputBuilder {
        <UpdateStateToolErrorModelOutputBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateStateToolErrorModelOutputBuilder {
    status: Option<DubbingErrorPayloadMessageType>,
    error: Option<String>,
}

impl UpdateStateToolErrorModelOutputBuilder {
    pub fn status(mut self, value: DubbingErrorPayloadMessageType) -> Self {
        self.status = Some(value);
        self
    }

    pub fn error(mut self, value: impl Into<String>) -> Self {
        self.error = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdateStateToolErrorModelOutput`].
    /// This method will fail if any of the following fields are not set:
    /// - [`status`](UpdateStateToolErrorModelOutputBuilder::status)
    /// - [`error`](UpdateStateToolErrorModelOutputBuilder::error)
    pub fn build(self) -> Result<UpdateStateToolErrorModelOutput, BuildError> {
        Ok(UpdateStateToolErrorModelOutput {
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            error: self
                .error
                .ok_or_else(|| BuildError::missing_field("error"))?,
        })
    }
}
