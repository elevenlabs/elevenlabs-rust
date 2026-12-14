pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct KnowledgeBaseDocumentEntry {
    #[serde(default)]
    pub document_id: String,
    #[serde(default)]
    pub content: String,
    /// Whether the document was cut to the configured character limit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub truncated: Option<bool>,
}

impl KnowledgeBaseDocumentEntry {
    pub fn builder() -> KnowledgeBaseDocumentEntryBuilder {
        <KnowledgeBaseDocumentEntryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct KnowledgeBaseDocumentEntryBuilder {
    document_id: Option<String>,
    content: Option<String>,
    truncated: Option<bool>,
}

impl KnowledgeBaseDocumentEntryBuilder {
    pub fn document_id(mut self, value: impl Into<String>) -> Self {
        self.document_id = Some(value.into());
        self
    }

    pub fn content(mut self, value: impl Into<String>) -> Self {
        self.content = Some(value.into());
        self
    }

    pub fn truncated(mut self, value: bool) -> Self {
        self.truncated = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`KnowledgeBaseDocumentEntry`].
    /// This method will fail if any of the following fields are not set:
    /// - [`document_id`](KnowledgeBaseDocumentEntryBuilder::document_id)
    /// - [`content`](KnowledgeBaseDocumentEntryBuilder::content)
    pub fn build(self) -> Result<KnowledgeBaseDocumentEntry, BuildError> {
        Ok(KnowledgeBaseDocumentEntry {
            document_id: self
                .document_id
                .ok_or_else(|| BuildError::missing_field("document_id"))?,
            content: self
                .content
                .ok_or_else(|| BuildError::missing_field("content"))?,
            truncated: self.truncated,
        })
    }
}
