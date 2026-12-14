pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum SendAudioChunk {
    InputAudioChunk(InputAudioChunk),
    UpdateKeyterms(UpdateKeyterms),
}

impl<'de> serde::Deserialize<'de> for SendAudioChunk {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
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

        if value
            .get("message_type")
            .and_then(serde_json::Value::as_str)
            == Some("update_keyterms")
        {
            matched_literal = true;
            if let Ok(parsed) = serde_json::from_value::<UpdateKeyterms>(value.clone()) {
                let best = matching_keys(&["message_type", "keyterms"]);
                let mut chosen = None;
                let score = matching_keys(&[
                    "message_type",
                    "audio_base_64",
                    "commit",
                    "previous_text",
                    "keyterm_library",
                ]);
                if score > best {
                    if let Ok(alternative) =
                        serde_json::from_value::<InputAudioChunk>(value.clone())
                    {
                        chosen = Some(Self::InputAudioChunk(alternative));
                    }
                }
                return Ok(chosen.unwrap_or(Self::UpdateKeyterms(parsed)));
            }
        }

        if !matched_literal {
            if let Ok(parsed) = serde_json::from_value::<InputAudioChunk>(value.clone()) {
                return Ok(Self::InputAudioChunk(parsed));
            }

            if let Ok(parsed) = serde_json::from_value::<UpdateKeyterms>(value.clone()) {
                return Ok(Self::UpdateKeyterms(parsed));
            }
        }

        Err(serde::de::Error::custom(
            "data did not match any variant of untagged enum SendAudioChunk",
        ))
    }
}

impl SendAudioChunk {
    pub fn is_input_audio_chunk(&self) -> bool {
        matches!(self, Self::InputAudioChunk(_))
    }

    pub fn as_input_audio_chunk(&self) -> Option<&InputAudioChunk> {
        match self {
            Self::InputAudioChunk(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_input_audio_chunk(self) -> Option<InputAudioChunk> {
        match self {
            Self::InputAudioChunk(value) => Some(value),
            _ => None,
        }
    }

    pub fn is_update_keyterms(&self) -> bool {
        matches!(self, Self::UpdateKeyterms(_))
    }

    pub fn as_update_keyterms(&self) -> Option<&UpdateKeyterms> {
        match self {
            Self::UpdateKeyterms(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_update_keyterms(self) -> Option<UpdateKeyterms> {
        match self {
            Self::UpdateKeyterms(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for SendAudioChunk {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InputAudioChunk(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::UpdateKeyterms(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
