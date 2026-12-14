pub use crate::prelude::*;

/// Query parameters for Get Reseller Workspace Billing Periods
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct BillingPeriodsGetQueryRequest {
    /// The latest N closed periods per workspace. Give this or `ended_after_unix`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub periods: Option<i64>,
    /// Closed periods that ended at or after this time, at most 366 days ago. Give this or `periods`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ended_after_unix: Option<i64>,
}

impl BillingPeriodsGetQueryRequest {
    pub fn builder() -> BillingPeriodsGetQueryRequestBuilder {
        <BillingPeriodsGetQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BillingPeriodsGetQueryRequestBuilder {
    periods: Option<i64>,
    ended_after_unix: Option<i64>,
}

impl BillingPeriodsGetQueryRequestBuilder {
    pub fn periods(mut self, value: i64) -> Self {
        self.periods = Some(value);
        self
    }

    pub fn ended_after_unix(mut self, value: i64) -> Self {
        self.ended_after_unix = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BillingPeriodsGetQueryRequest`].
    pub fn build(self) -> Result<BillingPeriodsGetQueryRequest, BuildError> {
        Ok(BillingPeriodsGetQueryRequest {
            periods: self.periods,
            ended_after_unix: self.ended_after_unix,
        })
    }
}
