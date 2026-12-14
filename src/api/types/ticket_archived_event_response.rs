pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TicketArchivedEventResponse {
    pub id: String,
    pub visibility: TicketEventVisibility,
    pub author: TicketArchivedEventResponseAuthor,
    #[serde(with = "crate::core::number_serializers::int")]
    pub created_at_unix_secs: i64,
    pub r#type: TicketArchivedEventResponseType,
}

impl TicketArchivedEventResponse {
    pub fn builder() -> TicketArchivedEventResponseBuilder {
        <TicketArchivedEventResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TicketArchivedEventResponseBuilder {
    id: Option<String>,
    visibility: Option<TicketEventVisibility>,
    author: Option<TicketArchivedEventResponseAuthor>,
    created_at_unix_secs: Option<i64>,
    r#type: Option<TicketArchivedEventResponseType>,
}

impl TicketArchivedEventResponseBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn visibility(mut self, value: TicketEventVisibility) -> Self {
        self.visibility = Some(value);
        self
    }

    pub fn author(mut self, value: TicketArchivedEventResponseAuthor) -> Self {
        self.author = Some(value);
        self
    }

    pub fn created_at_unix_secs(mut self, value: i64) -> Self {
        self.created_at_unix_secs = Some(value);
        self
    }

    pub fn r#type(mut self, value: TicketArchivedEventResponseType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TicketArchivedEventResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](TicketArchivedEventResponseBuilder::id)
    /// - [`visibility`](TicketArchivedEventResponseBuilder::visibility)
    /// - [`author`](TicketArchivedEventResponseBuilder::author)
    /// - [`created_at_unix_secs`](TicketArchivedEventResponseBuilder::created_at_unix_secs)
    /// - [`r#type`](TicketArchivedEventResponseBuilder::type)
    pub fn build(self) -> Result<TicketArchivedEventResponse, BuildError> {
        Ok(TicketArchivedEventResponse {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            visibility: self
                .visibility
                .ok_or_else(|| BuildError::missing_field("visibility"))?,
            author: self
                .author
                .ok_or_else(|| BuildError::missing_field("author"))?,
            created_at_unix_secs: self
                .created_at_unix_secs
                .ok_or_else(|| BuildError::missing_field("created_at_unix_secs"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
