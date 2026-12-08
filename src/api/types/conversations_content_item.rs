pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(untagged)]
#[non_exhaustive]
pub enum ContentItem {
    TextContentPart(TextContentPart),
    FileContentPart(FileContentPart),

    /// Catch-all variant for unrecognized discriminant values.
    /// If the server sends a discriminant not recognized by the current SDK
    /// version, the raw payload is captured here so callers can still inspect it.
    __Unknown(serde_json::Value),
}

impl<'de> serde::Deserialize<'de> for ContentItem {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;

        let mut matched_literal = false;

        if value.get("type").and_then(serde_json::Value::as_str) == Some("text") {
            matched_literal = true;
            if let Ok(parsed) = serde_json::from_value::<TextContentPart>(value.clone()) {
                return Ok(Self::TextContentPart(parsed));
            }
        }

        if value.get("type").and_then(serde_json::Value::as_str) == Some("file") {
            matched_literal = true;
            if let Ok(parsed) = serde_json::from_value::<FileContentPart>(value.clone()) {
                return Ok(Self::FileContentPart(parsed));
            }
        }

        if !matched_literal {
            if value.get("type").is_some_and(serde_json::Value::is_string) {
                return Ok(Self::__Unknown(value));
            }

            if let Ok(parsed) = serde_json::from_value::<TextContentPart>(value.clone()) {
                return Ok(Self::TextContentPart(parsed));
            }

            if let Ok(parsed) = serde_json::from_value::<FileContentPart>(value.clone()) {
                return Ok(Self::FileContentPart(parsed));
            }

            return Ok(Self::__Unknown(value));
        }

        Err(serde::de::Error::custom(
            "data did not match any variant of untagged enum ContentItem",
        ))
    }
}

impl ContentItem {
    pub fn is_text_content_part(&self) -> bool {
        matches!(self, Self::TextContentPart(_))
    }

    pub fn as_text_content_part(&self) -> Option<&TextContentPart> {
        match self {
            Self::TextContentPart(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_text_content_part(self) -> Option<TextContentPart> {
        match self {
            Self::TextContentPart(value) => Some(value),
            _ => None,
        }
    }

    pub fn is_file_content_part(&self) -> bool {
        matches!(self, Self::FileContentPart(_))
    }

    pub fn as_file_content_part(&self) -> Option<&FileContentPart> {
        match self {
            Self::FileContentPart(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_file_content_part(self) -> Option<FileContentPart> {
        match self {
            Self::FileContentPart(value) => Some(value),
            _ => None,
        }
    }

    pub fn is_unknown(&self) -> bool {
        matches!(self, Self::__Unknown(_))
    }

    pub fn as_unknown(&self) -> Option<&serde_json::Value> {
        match self {
            Self::__Unknown(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_unknown(self) -> Option<serde_json::Value> {
        match self {
            Self::__Unknown(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for ContentItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TextContentPart(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::FileContentPart(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::__Unknown(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
