pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum EntriesItem {
    #[serde(rename = "chunk")]
    Chunk {
        #[serde(flatten)]
        data: KnowledgeBaseChunkEntry,
    },

    #[serde(rename = "document")]
    Document {
        #[serde(flatten)]
        data: KnowledgeBaseDocumentEntry,
    },

    /// Catch-all variant for unrecognized discriminant values.
    /// If the server sends a discriminant not recognized by the current SDK
    /// version, the raw payload is captured here so callers can still inspect it.
    #[serde(untagged)]
    __Unknown(serde_json::Value),
}

impl EntriesItem {
    pub fn is_chunk(&self) -> bool {
        matches!(self, Self::Chunk { .. })
    }

    pub fn as_chunk(&self) -> Option<&KnowledgeBaseChunkEntry> {
        match self {
            Self::Chunk { data } => Some(data),
            _ => None,
        }
    }

    pub fn into_chunk(self) -> Option<KnowledgeBaseChunkEntry> {
        match self {
            Self::Chunk { data } => Some(data),
            _ => None,
        }
    }

    pub fn is_document(&self) -> bool {
        matches!(self, Self::Document { .. })
    }

    pub fn as_document(&self) -> Option<&KnowledgeBaseDocumentEntry> {
        match self {
            Self::Document { data } => Some(data),
            _ => None,
        }
    }

    pub fn into_document(self) -> Option<KnowledgeBaseDocumentEntry> {
        match self {
            Self::Document { data } => Some(data),
            _ => None,
        }
    }
}
