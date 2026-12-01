pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct SlackPlatformMetadata {
    #[serde(default)]
    pub channel_id: String,
    #[serde(default)]
    pub thread_ts: String,
    #[serde(default)]
    pub slack_user_id: String,
    #[serde(default)]
    pub team_id: String,
    #[serde(default)]
    pub trigger_message_ts: String,
    #[serde(default)]
    pub channel_type: Option<String>,
}

impl SlackPlatformMetadata {
    pub fn builder() -> SlackPlatformMetadataBuilder {
        <SlackPlatformMetadataBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SlackPlatformMetadataBuilder {
    channel_id: Option<String>,
    thread_ts: Option<String>,
    slack_user_id: Option<String>,
    team_id: Option<String>,
    trigger_message_ts: Option<String>,
    channel_type: Option<String>,
}

impl SlackPlatformMetadataBuilder {
    pub fn channel_id(mut self, value: impl Into<String>) -> Self {
        self.channel_id = Some(value.into());
        self
    }

    pub fn thread_ts(mut self, value: impl Into<String>) -> Self {
        self.thread_ts = Some(value.into());
        self
    }

    pub fn slack_user_id(mut self, value: impl Into<String>) -> Self {
        self.slack_user_id = Some(value.into());
        self
    }

    pub fn team_id(mut self, value: impl Into<String>) -> Self {
        self.team_id = Some(value.into());
        self
    }

    pub fn trigger_message_ts(mut self, value: impl Into<String>) -> Self {
        self.trigger_message_ts = Some(value.into());
        self
    }

    pub fn channel_type(mut self, value: impl Into<String>) -> Self {
        self.channel_type = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SlackPlatformMetadata`].
    /// This method will fail if any of the following fields are not set:
    /// - [`channel_id`](SlackPlatformMetadataBuilder::channel_id)
    /// - [`thread_ts`](SlackPlatformMetadataBuilder::thread_ts)
    /// - [`slack_user_id`](SlackPlatformMetadataBuilder::slack_user_id)
    /// - [`team_id`](SlackPlatformMetadataBuilder::team_id)
    /// - [`trigger_message_ts`](SlackPlatformMetadataBuilder::trigger_message_ts)
    pub fn build(self) -> Result<SlackPlatformMetadata, BuildError> {
        Ok(SlackPlatformMetadata {
            channel_id: self
                .channel_id
                .ok_or_else(|| BuildError::missing_field("channel_id"))?,
            thread_ts: self
                .thread_ts
                .ok_or_else(|| BuildError::missing_field("thread_ts"))?,
            slack_user_id: self
                .slack_user_id
                .ok_or_else(|| BuildError::missing_field("slack_user_id"))?,
            team_id: self
                .team_id
                .ok_or_else(|| BuildError::missing_field("team_id"))?,
            trigger_message_ts: self
                .trigger_message_ts
                .ok_or_else(|| BuildError::missing_field("trigger_message_ts"))?,
            channel_type: self.channel_type,
        })
    }
}
