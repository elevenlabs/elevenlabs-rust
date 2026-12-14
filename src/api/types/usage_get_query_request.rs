pub use crate::prelude::*;

/// Query parameters for Get Reseller Workspace Usage
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UsageGetQueryRequest {
    /// Start of the usage window, inclusive
    pub start_unix: i64,
    /// End of the usage window, exclusive
    pub end_unix: i64,
}

impl UsageGetQueryRequest {
    pub fn builder() -> UsageGetQueryRequestBuilder {
        <UsageGetQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UsageGetQueryRequestBuilder {
    start_unix: Option<i64>,
    end_unix: Option<i64>,
}

impl UsageGetQueryRequestBuilder {
    pub fn start_unix(mut self, value: i64) -> Self {
        self.start_unix = Some(value);
        self
    }

    pub fn end_unix(mut self, value: i64) -> Self {
        self.end_unix = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UsageGetQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`start_unix`](UsageGetQueryRequestBuilder::start_unix)
    /// - [`end_unix`](UsageGetQueryRequestBuilder::end_unix)
    pub fn build(self) -> Result<UsageGetQueryRequest, BuildError> {
        Ok(UsageGetQueryRequest {
            start_unix: self
                .start_unix
                .ok_or_else(|| BuildError::missing_field("start_unix"))?,
            end_unix: self
                .end_unix
                .ok_or_else(|| BuildError::missing_field("end_unix"))?,
        })
    }
}
