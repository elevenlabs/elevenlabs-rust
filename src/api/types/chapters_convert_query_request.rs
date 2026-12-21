pub use crate::prelude::*;

/// Query parameters for Convert Chapter
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ChaptersConvertQueryRequest {
    /// Whether to also regenerate the converted paragraphs whose audio no longer matches the current settings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub regenerate_outdated: Option<bool>,
}

impl ChaptersConvertQueryRequest {
    pub fn builder() -> ChaptersConvertQueryRequestBuilder {
        <ChaptersConvertQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ChaptersConvertQueryRequestBuilder {
    regenerate_outdated: Option<bool>,
}

impl ChaptersConvertQueryRequestBuilder {
    pub fn regenerate_outdated(mut self, value: bool) -> Self {
        self.regenerate_outdated = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ChaptersConvertQueryRequest`].
    pub fn build(self) -> Result<ChaptersConvertQueryRequest, BuildError> {
        Ok(ChaptersConvertQueryRequest {
            regenerate_outdated: self.regenerate_outdated,
        })
    }
}
