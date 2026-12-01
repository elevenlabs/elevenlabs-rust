pub use crate::prelude::*;

/// Query parameters for List Reseller Workspaces
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct WorkspacesListQueryRequest {
    /// Pagination cursor from previous response
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Number of workspaces per page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    /// Case-insensitive substring of the business name
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search: Option<String>,
    /// Order of the workspaces, newest first by default
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<ResellerWorkspaceSort>,
}

impl WorkspacesListQueryRequest {
    pub fn builder() -> WorkspacesListQueryRequestBuilder {
        <WorkspacesListQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WorkspacesListQueryRequestBuilder {
    cursor: Option<String>,
    page_size: Option<i64>,
    search: Option<String>,
    sort: Option<ResellerWorkspaceSort>,
}

impl WorkspacesListQueryRequestBuilder {
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    pub fn page_size(mut self, value: i64) -> Self {
        self.page_size = Some(value);
        self
    }

    pub fn search(mut self, value: impl Into<String>) -> Self {
        self.search = Some(value.into());
        self
    }

    pub fn sort(mut self, value: ResellerWorkspaceSort) -> Self {
        self.sort = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WorkspacesListQueryRequest`].
    pub fn build(self) -> Result<WorkspacesListQueryRequest, BuildError> {
        Ok(WorkspacesListQueryRequest {
            cursor: self.cursor,
            page_size: self.page_size,
            search: self.search,
            sort: self.sort,
        })
    }
}
