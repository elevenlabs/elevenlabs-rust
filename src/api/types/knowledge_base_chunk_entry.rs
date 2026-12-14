pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct KnowledgeBaseChunkEntry {
    #[serde(default)]
    pub document_id: String,
    #[serde(default)]
    pub content: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_url: Option<String>,
}

impl KnowledgeBaseChunkEntry {
    pub fn builder() -> KnowledgeBaseChunkEntryBuilder {
        <KnowledgeBaseChunkEntryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct KnowledgeBaseChunkEntryBuilder {
    document_id: Option<String>,
    content: Option<String>,
    source_url: Option<String>,
}

impl KnowledgeBaseChunkEntryBuilder {
    pub fn document_id(mut self, value: impl Into<String>) -> Self {
        self.document_id = Some(value.into());
        self
    }

    pub fn content(mut self, value: impl Into<String>) -> Self {
        self.content = Some(value.into());
        self
    }

    pub fn source_url(mut self, value: impl Into<String>) -> Self {
        self.source_url = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`KnowledgeBaseChunkEntry`].
    /// This method will fail if any of the following fields are not set:
    /// - [`document_id`](KnowledgeBaseChunkEntryBuilder::document_id)
    /// - [`content`](KnowledgeBaseChunkEntryBuilder::content)
    pub fn build(self) -> Result<KnowledgeBaseChunkEntry, BuildError> {
        Ok(KnowledgeBaseChunkEntry {
            document_id: self
                .document_id
                .ok_or_else(|| BuildError::missing_field("document_id"))?,
            content: self
                .content
                .ok_or_else(|| BuildError::missing_field("content"))?,
            source_url: self.source_url,
        })
    }
}
