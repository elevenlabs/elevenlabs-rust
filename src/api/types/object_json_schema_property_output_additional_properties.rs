pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(untagged)]
pub enum ObjectJsonSchemaPropertyOutputAdditionalProperties {
    LiteralJsonSchemaProperty(LiteralJsonSchemaProperty),
    ObjectJsonSchemaPropertyOutput(ObjectJsonSchemaPropertyOutput),
    ArrayJsonSchemaPropertyOutput(ArrayJsonSchemaPropertyOutput),
    AnyOfJsonSchemaPropertyOutput(AnyOfJsonSchemaPropertyOutput),
}

impl<'de> serde::Deserialize<'de> for ObjectJsonSchemaPropertyOutputAdditionalProperties {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
        let has_any_key = |keys: &[&str]| {
            value
                .as_object()
                .map(|object| keys.iter().any(|key| object.contains_key(*key)))
                .unwrap_or(false)
        };
        let matching_keys = |keys: &[&str]| {
            value
                .as_object()
                .map(|object| {
                    object
                        .keys()
                        .filter(|key| keys.contains(&key.as_str()))
                        .count()
                })
                .unwrap_or(0)
        };

        let mut matched_literal = false;

        if value.get("type").and_then(serde_json::Value::as_str) == Some("object") {
            matched_literal = true;
            if let Ok(parsed) =
                serde_json::from_value::<ObjectJsonSchemaPropertyOutput>(value.clone())
            {
                let best = matching_keys(&[
                    "description",
                    "dynamic_variable",
                    "constant_value",
                    "is_omitted",
                    "type",
                    "required",
                    "properties",
                    "required_constraints",
                    "additional_properties",
                ]);
                let mut chosen = None;
                let score = matching_keys(&[
                    "type",
                    "description",
                    "enum",
                    "is_system_provided",
                    "dynamic_variable",
                    "allowed_values",
                    "allowed_values_dynamic_variable",
                    "constant_value",
                    "is_omitted",
                ]);
                if score > best {
                    if let Ok(alternative) =
                        serde_json::from_value::<LiteralJsonSchemaProperty>(value.clone())
                    {
                        chosen = Some(Self::LiteralJsonSchemaProperty(alternative));
                    }
                }
                return Ok(chosen.unwrap_or(Self::ObjectJsonSchemaPropertyOutput(parsed)));
            }
        }

        if value.get("type").and_then(serde_json::Value::as_str) == Some("array") {
            matched_literal = true;
            if let Ok(parsed) =
                serde_json::from_value::<ArrayJsonSchemaPropertyOutput>(value.clone())
            {
                let best = matching_keys(&[
                    "description",
                    "dynamic_variable",
                    "constant_value",
                    "is_omitted",
                    "type",
                    "items",
                ]);
                let mut chosen = None;
                let score = matching_keys(&[
                    "type",
                    "description",
                    "enum",
                    "is_system_provided",
                    "dynamic_variable",
                    "allowed_values",
                    "allowed_values_dynamic_variable",
                    "constant_value",
                    "is_omitted",
                ]);
                if score > best {
                    if let Ok(alternative) =
                        serde_json::from_value::<LiteralJsonSchemaProperty>(value.clone())
                    {
                        chosen = Some(Self::LiteralJsonSchemaProperty(alternative));
                    }
                }
                return Ok(chosen.unwrap_or(Self::ArrayJsonSchemaPropertyOutput(parsed)));
            }
        }

        if !matched_literal {
            if let Ok(parsed) = serde_json::from_value::<LiteralJsonSchemaProperty>(value.clone()) {
                return Ok(Self::LiteralJsonSchemaProperty(parsed));
            }

            if has_any_key(&[
                "description",
                "dynamic_variable",
                "constant_value",
                "is_omitted",
                "type",
                "required",
                "properties",
                "required_constraints",
                "additional_properties",
            ]) {
                if let Ok(parsed) =
                    serde_json::from_value::<ObjectJsonSchemaPropertyOutput>(value.clone())
                {
                    return Ok(Self::ObjectJsonSchemaPropertyOutput(parsed));
                }
            }

            if has_any_key(&[
                "description",
                "dynamic_variable",
                "constant_value",
                "is_omitted",
                "type",
                "items",
            ]) {
                if let Ok(parsed) =
                    serde_json::from_value::<ArrayJsonSchemaPropertyOutput>(value.clone())
                {
                    return Ok(Self::ArrayJsonSchemaPropertyOutput(parsed));
                }
            }

            if let Ok(parsed) =
                serde_json::from_value::<AnyOfJsonSchemaPropertyOutput>(value.clone())
            {
                return Ok(Self::AnyOfJsonSchemaPropertyOutput(parsed));
            }
        }

        Err(serde::de::Error::custom(
            "data did not match any variant of untagged enum ObjectJsonSchemaPropertyOutputAdditionalProperties",
        ))
    }
}

impl ObjectJsonSchemaPropertyOutputAdditionalProperties {
    pub fn is_literal_json_schema_property(&self) -> bool {
        matches!(self, Self::LiteralJsonSchemaProperty(_))
    }

    pub fn as_literal_json_schema_property(&self) -> Option<&LiteralJsonSchemaProperty> {
        match self {
            Self::LiteralJsonSchemaProperty(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_literal_json_schema_property(self) -> Option<LiteralJsonSchemaProperty> {
        match self {
            Self::LiteralJsonSchemaProperty(value) => Some(value),
            _ => None,
        }
    }

    pub fn is_object_json_schema_property_output(&self) -> bool {
        matches!(self, Self::ObjectJsonSchemaPropertyOutput(_))
    }

    pub fn as_object_json_schema_property_output(&self) -> Option<&ObjectJsonSchemaPropertyOutput> {
        match self {
            Self::ObjectJsonSchemaPropertyOutput(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_object_json_schema_property_output(self) -> Option<ObjectJsonSchemaPropertyOutput> {
        match self {
            Self::ObjectJsonSchemaPropertyOutput(value) => Some(value),
            _ => None,
        }
    }

    pub fn is_array_json_schema_property_output(&self) -> bool {
        matches!(self, Self::ArrayJsonSchemaPropertyOutput(_))
    }

    pub fn as_array_json_schema_property_output(&self) -> Option<&ArrayJsonSchemaPropertyOutput> {
        match self {
            Self::ArrayJsonSchemaPropertyOutput(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_array_json_schema_property_output(self) -> Option<ArrayJsonSchemaPropertyOutput> {
        match self {
            Self::ArrayJsonSchemaPropertyOutput(value) => Some(value),
            _ => None,
        }
    }

    pub fn is_any_of_json_schema_property_output(&self) -> bool {
        matches!(self, Self::AnyOfJsonSchemaPropertyOutput(_))
    }

    pub fn as_any_of_json_schema_property_output(&self) -> Option<&AnyOfJsonSchemaPropertyOutput> {
        match self {
            Self::AnyOfJsonSchemaPropertyOutput(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_any_of_json_schema_property_output(self) -> Option<AnyOfJsonSchemaPropertyOutput> {
        match self {
            Self::AnyOfJsonSchemaPropertyOutput(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for ObjectJsonSchemaPropertyOutputAdditionalProperties {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LiteralJsonSchemaProperty(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::ObjectJsonSchemaPropertyOutput(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::ArrayJsonSchemaPropertyOutput(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::AnyOfJsonSchemaPropertyOutput(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}

impl Default for ObjectJsonSchemaPropertyOutputAdditionalProperties {
    fn default() -> Self {
        ObjectJsonSchemaPropertyOutputAdditionalProperties::ObjectJsonSchemaPropertyOutput(
            Default::default(),
        )
    }
}
