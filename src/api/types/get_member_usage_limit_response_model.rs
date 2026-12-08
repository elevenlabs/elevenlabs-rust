pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct GetMemberUsageLimitResponseModel {
    /// Monthly credit usage limit of the member or service account. Null when no limit is set.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::int::option")]
    pub usage_limit: Option<i64>,
}

impl GetMemberUsageLimitResponseModel {
    pub fn builder() -> GetMemberUsageLimitResponseModelBuilder {
        <GetMemberUsageLimitResponseModelBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetMemberUsageLimitResponseModelBuilder {
    usage_limit: Option<i64>,
}

impl GetMemberUsageLimitResponseModelBuilder {
    pub fn usage_limit(mut self, value: i64) -> Self {
        self.usage_limit = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetMemberUsageLimitResponseModel`].
    pub fn build(self) -> Result<GetMemberUsageLimitResponseModel, BuildError> {
        Ok(GetMemberUsageLimitResponseModel {
            usage_limit: self.usage_limit,
        })
    }
}
