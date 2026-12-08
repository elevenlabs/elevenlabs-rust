pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum ResellerWelcomeCopyRequestCtaLabelItem {
    #[serde(rename = "placeholder")]
    Placeholder {
        #[serde(flatten)]
        data: PlaceholderBlock,
    },

    #[serde(rename = "text")]
    Text {
        #[serde(flatten)]
        data: TextBlock,
    },

    /// Catch-all variant for unrecognized discriminant values.
    /// If the server sends a discriminant not recognized by the current SDK
    /// version, the raw payload is captured here so callers can still inspect it.
    #[serde(untagged)]
    __Unknown(serde_json::Value),
}

impl ResellerWelcomeCopyRequestCtaLabelItem {
    pub fn is_placeholder(&self) -> bool {
        matches!(self, Self::Placeholder { .. })
    }

    pub fn as_placeholder(&self) -> Option<&PlaceholderBlock> {
        match self {
            Self::Placeholder { data } => Some(data),
            _ => None,
        }
    }

    pub fn into_placeholder(self) -> Option<PlaceholderBlock> {
        match self {
            Self::Placeholder { data } => Some(data),
            _ => None,
        }
    }

    pub fn is_text(&self) -> bool {
        matches!(self, Self::Text { .. })
    }

    pub fn as_text(&self) -> Option<&TextBlock> {
        match self {
            Self::Text { data } => Some(data),
            _ => None,
        }
    }

    pub fn into_text(self) -> Option<TextBlock> {
        match self {
            Self::Text { data } => Some(data),
            _ => None,
        }
    }
}
