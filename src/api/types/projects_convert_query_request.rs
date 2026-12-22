pub use crate::prelude::*;

/// Query parameters for Convert Studio Project
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ProjectsConvertQueryRequest {
    /// Whether to also regenerate the converted paragraphs whose audio no longer matches the current settings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub regenerate_outdated: Option<bool>,
}

impl ProjectsConvertQueryRequest {
    pub fn builder() -> ProjectsConvertQueryRequestBuilder {
        <ProjectsConvertQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProjectsConvertQueryRequestBuilder {
    regenerate_outdated: Option<bool>,
}

impl ProjectsConvertQueryRequestBuilder {
    pub fn regenerate_outdated(mut self, value: bool) -> Self {
        self.regenerate_outdated = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ProjectsConvertQueryRequest`].
    pub fn build(self) -> Result<ProjectsConvertQueryRequest, BuildError> {
        Ok(ProjectsConvertQueryRequest {
            regenerate_outdated: self.regenerate_outdated,
        })
    }
}
