pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ModelId1 {
    DubbingV1,
    DubbingV2,
    DubbingV2_5,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for ModelId1 {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::DubbingV1 => serializer.serialize_str("dubbing_v1"),
            Self::DubbingV2 => serializer.serialize_str("dubbing_v2"),
            Self::DubbingV2_5 => serializer.serialize_str("dubbing_v2.5"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for ModelId1 {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "dubbing_v1" => Ok(Self::DubbingV1),
            "dubbing_v2" => Ok(Self::DubbingV2),
            "dubbing_v2.5" => Ok(Self::DubbingV2_5),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for ModelId1 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DubbingV1 => write!(f, "dubbing_v1"),
            Self::DubbingV2 => write!(f, "dubbing_v2"),
            Self::DubbingV2_5 => write!(f, "dubbing_v2.5"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
