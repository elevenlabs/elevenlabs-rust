pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum BodyCreateDubbingProjectV1DubbingProjectPostModelId {
    ModelId1(ModelId1),
    String(String),
}

impl BodyCreateDubbingProjectV1DubbingProjectPostModelId {
    pub fn is_model_id1(&self) -> bool {
        matches!(self, Self::ModelId1(_))
    }

    pub fn as_model_id1(&self) -> Option<&ModelId1> {
        match self {
            Self::ModelId1(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_model_id1(self) -> Option<ModelId1> {
        match self {
            Self::ModelId1(value) => Some(value),
            _ => None,
        }
    }

    pub fn is_string(&self) -> bool {
        matches!(self, Self::String(_))
    }

    pub fn as_string(&self) -> Option<&String> {
        match self {
            Self::String(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_string(self) -> Option<String> {
        match self {
            Self::String(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for BodyCreateDubbingProjectV1DubbingProjectPostModelId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ModelId1(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::String(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}

impl Default for BodyCreateDubbingProjectV1DubbingProjectPostModelId {
    fn default() -> Self {
        BodyCreateDubbingProjectV1DubbingProjectPostModelId::String(Default::default())
    }
}
