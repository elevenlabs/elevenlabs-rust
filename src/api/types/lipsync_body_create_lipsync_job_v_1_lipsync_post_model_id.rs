pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum BodyCreateLipsyncJobV1LipsyncPostModelId {
    ElevenLipsyncV1,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for BodyCreateLipsyncJobV1LipsyncPostModelId {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::ElevenLipsyncV1 => serializer.serialize_str("eleven_lipsync_v1"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for BodyCreateLipsyncJobV1LipsyncPostModelId {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "eleven_lipsync_v1" => Ok(Self::ElevenLipsyncV1),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for BodyCreateLipsyncJobV1LipsyncPostModelId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ElevenLipsyncV1 => write!(f, "eleven_lipsync_v1"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
