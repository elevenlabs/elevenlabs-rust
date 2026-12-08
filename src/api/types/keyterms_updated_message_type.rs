pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum KeytermsUpdatedMessageType {
    KeytermsUpdated,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for KeytermsUpdatedMessageType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::KeytermsUpdated => serializer.serialize_str("keyterms_updated"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for KeytermsUpdatedMessageType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "keyterms_updated" => Ok(Self::KeytermsUpdated),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for KeytermsUpdatedMessageType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::KeytermsUpdated => write!(f, "keyterms_updated"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
