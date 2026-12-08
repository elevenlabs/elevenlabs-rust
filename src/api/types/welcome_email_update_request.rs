pub use crate::prelude::*;

/// Request for Update (body + query parameters)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WelcomeEmailUpdateRequest {
    #[serde(skip)]
    pub language: Option<GetLanguage>,
    pub body: ResellerWelcomeCopyRequest,
}

impl WelcomeEmailUpdateRequest {
    pub fn builder() -> WelcomeEmailUpdateRequestBuilder {
        <WelcomeEmailUpdateRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WelcomeEmailUpdateRequestBuilder {
    language: Option<GetLanguage>,
    body: Option<ResellerWelcomeCopyRequest>,
}

impl WelcomeEmailUpdateRequestBuilder {
    pub fn language(mut self, value: GetLanguage) -> Self {
        self.language = Some(value);
        self
    }

    pub fn body(mut self, value: ResellerWelcomeCopyRequest) -> Self {
        self.body = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WelcomeEmailUpdateRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`body`](WelcomeEmailUpdateRequestBuilder::body)
    pub fn build(self) -> Result<WelcomeEmailUpdateRequest, BuildError> {
        Ok(WelcomeEmailUpdateRequest {
            language: self.language,
            body: self.body.ok_or_else(|| BuildError::missing_field("body"))?,
        })
    }
}
