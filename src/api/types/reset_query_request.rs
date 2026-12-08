pub use crate::prelude::*;

/// Query parameters for Reset Reseller Welcome Email
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ResetQueryRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<GetLanguage>,
}

impl ResetQueryRequest {
    pub fn builder() -> ResetQueryRequestBuilder {
        <ResetQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ResetQueryRequestBuilder {
    language: Option<GetLanguage>,
}

impl ResetQueryRequestBuilder {
    pub fn language(mut self, value: GetLanguage) -> Self {
        self.language = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ResetQueryRequest`].
    pub fn build(self) -> Result<ResetQueryRequest, BuildError> {
        Ok(ResetQueryRequest {
            language: self.language,
        })
    }
}
