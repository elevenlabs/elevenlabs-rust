pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum UpdateKeytermsMessageType {
    UpdateKeyterms,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for UpdateKeytermsMessageType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::UpdateKeyterms => serializer.serialize_str("update_keyterms"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for UpdateKeytermsMessageType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "update_keyterms" => Ok(Self::UpdateKeyterms),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for UpdateKeytermsMessageType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UpdateKeyterms => write!(f, "update_keyterms"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
