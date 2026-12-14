pub use crate::prelude::*;

/// Query parameters for List Reseller Workspaces Usage
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UsageListQueryRequest {
    /// Start of the usage window, inclusive
    pub start_unix: i64,
    /// End of the usage window, exclusive
    pub end_unix: i64,
    /// Pagination cursor from previous response
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Number of workspaces per page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
}

impl UsageListQueryRequest {
    pub fn builder() -> UsageListQueryRequestBuilder {
        <UsageListQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UsageListQueryRequestBuilder {
    start_unix: Option<i64>,
    end_unix: Option<i64>,
    cursor: Option<String>,
    page_size: Option<i64>,
}

impl UsageListQueryRequestBuilder {
    pub fn start_unix(mut self, value: i64) -> Self {
        self.start_unix = Some(value);
        self
    }

    pub fn end_unix(mut self, value: i64) -> Self {
        self.end_unix = Some(value);
        self
    }

    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    pub fn page_size(mut self, value: i64) -> Self {
        self.page_size = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UsageListQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`start_unix`](UsageListQueryRequestBuilder::start_unix)
    /// - [`end_unix`](UsageListQueryRequestBuilder::end_unix)
    pub fn build(self) -> Result<UsageListQueryRequest, BuildError> {
        Ok(UsageListQueryRequest {
            start_unix: self
                .start_unix
                .ok_or_else(|| BuildError::missing_field("start_unix"))?,
            end_unix: self
                .end_unix
                .ok_or_else(|| BuildError::missing_field("end_unix"))?,
            cursor: self.cursor,
            page_size: self.page_size,
        })
    }
}
