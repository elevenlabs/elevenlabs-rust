pub use crate::prelude::*;

/// Query parameters for Get Reseller Welcome Email
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct WelcomeEmailGetQueryRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<GetLanguage>,
}

impl WelcomeEmailGetQueryRequest {
    pub fn builder() -> WelcomeEmailGetQueryRequestBuilder {
        <WelcomeEmailGetQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WelcomeEmailGetQueryRequestBuilder {
    language: Option<GetLanguage>,
}

impl WelcomeEmailGetQueryRequestBuilder {
    pub fn language(mut self, value: GetLanguage) -> Self {
        self.language = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WelcomeEmailGetQueryRequest`].
    pub fn build(self) -> Result<WelcomeEmailGetQueryRequest, BuildError> {
        Ok(WelcomeEmailGetQueryRequest {
            language: self.language,
        })
    }
}
