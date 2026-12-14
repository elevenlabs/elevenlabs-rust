pub use crate::prelude::*;

/// Query parameters for List Reseller Workspaces Billing Periods
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct BillingPeriodsListQueryRequest {
    /// The latest N closed periods per workspace. Give this or `ended_after_unix`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub periods: Option<i64>,
    /// Closed periods that ended at or after this time, at most 366 days ago. Give this or `periods`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ended_after_unix: Option<i64>,
    /// Pagination cursor from previous response
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Number of workspaces per page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
}

impl BillingPeriodsListQueryRequest {
    pub fn builder() -> BillingPeriodsListQueryRequestBuilder {
        <BillingPeriodsListQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BillingPeriodsListQueryRequestBuilder {
    periods: Option<i64>,
    ended_after_unix: Option<i64>,
    cursor: Option<String>,
    page_size: Option<i64>,
}

impl BillingPeriodsListQueryRequestBuilder {
    pub fn periods(mut self, value: i64) -> Self {
        self.periods = Some(value);
        self
    }

    pub fn ended_after_unix(mut self, value: i64) -> Self {
        self.ended_after_unix = Some(value);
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

    /// Consumes the builder and constructs a [`BillingPeriodsListQueryRequest`].
    pub fn build(self) -> Result<BillingPeriodsListQueryRequest, BuildError> {
        Ok(BillingPeriodsListQueryRequest {
            periods: self.periods,
            ended_after_unix: self.ended_after_unix,
            cursor: self.cursor,
            page_size: self.page_size,
        })
    }
}
