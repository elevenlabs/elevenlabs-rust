pub use crate::prelude::*;

/// Query parameters for List Reseller Bulk Operations
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct BulkOperationsListQueryRequest {
    /// Pagination cursor from previous response
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Number of bulk operations per page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
}

impl BulkOperationsListQueryRequest {
    pub fn builder() -> BulkOperationsListQueryRequestBuilder {
        <BulkOperationsListQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BulkOperationsListQueryRequestBuilder {
    cursor: Option<String>,
    page_size: Option<i64>,
}

impl BulkOperationsListQueryRequestBuilder {
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    pub fn page_size(mut self, value: i64) -> Self {
        self.page_size = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BulkOperationsListQueryRequest`].
    pub fn build(self) -> Result<BulkOperationsListQueryRequest, BuildError> {
        Ok(BulkOperationsListQueryRequest {
            cursor: self.cursor,
            page_size: self.page_size,
        })
    }
}
