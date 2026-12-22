pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum AddBlockedReason {
    CustomRatesDisabledByWorkspace,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for AddBlockedReason {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::CustomRatesDisabledByWorkspace => {
                serializer.serialize_str("custom_rates_disabled_by_workspace")
            }
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for AddBlockedReason {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "custom_rates_disabled_by_workspace" => Ok(Self::CustomRatesDisabledByWorkspace),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for AddBlockedReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CustomRatesDisabledByWorkspace => write!(f, "custom_rates_disabled_by_workspace"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
