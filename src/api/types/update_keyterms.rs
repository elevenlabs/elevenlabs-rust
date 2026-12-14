pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct UpdateKeyterms {
    pub message_type: UpdateKeytermsMessageType,
    pub keyterms: Vec<String>,
}

impl UpdateKeyterms {
    pub fn builder() -> UpdateKeytermsBuilder {
        <UpdateKeytermsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateKeytermsBuilder {
    message_type: Option<UpdateKeytermsMessageType>,
    keyterms: Option<Vec<String>>,
}

impl UpdateKeytermsBuilder {
    pub fn message_type(mut self, value: UpdateKeytermsMessageType) -> Self {
        self.message_type = Some(value);
        self
    }

    pub fn keyterms(mut self, value: Vec<String>) -> Self {
        self.keyterms = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateKeyterms`].
    /// This method will fail if any of the following fields are not set:
    /// - [`message_type`](UpdateKeytermsBuilder::message_type)
    /// - [`keyterms`](UpdateKeytermsBuilder::keyterms)
    pub fn build(self) -> Result<UpdateKeyterms, BuildError> {
        Ok(UpdateKeyterms {
            message_type: self
                .message_type
                .ok_or_else(|| BuildError::missing_field("message_type"))?,
            keyterms: self
                .keyterms
                .ok_or_else(|| BuildError::missing_field("keyterms"))?,
        })
    }
}
