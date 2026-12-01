pub use crate::prelude::*;

/// Request body for the Creatify Aurora 2.0 lipsync video model.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CreatifyAurora2Request {
    /// Include to send the generation's result to the workspace's configured flows webhooks once it completes or fails. The webhook payload matches the terminal response of the corresponding GET endpoint.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook: Option<WebhookTarget>,
    pub image: ImageReference,
    pub audio: AudioReference,
    /// The resolution of the output video.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolution: Option<CreatifyAurora2RequestResolution>,
}

impl CreatifyAurora2Request {
    pub fn builder() -> CreatifyAurora2RequestBuilder {
        <CreatifyAurora2RequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreatifyAurora2RequestBuilder {
    webhook: Option<WebhookTarget>,
    image: Option<ImageReference>,
    audio: Option<AudioReference>,
    resolution: Option<CreatifyAurora2RequestResolution>,
}

impl CreatifyAurora2RequestBuilder {
    pub fn webhook(mut self, value: WebhookTarget) -> Self {
        self.webhook = Some(value);
        self
    }

    pub fn image(mut self, value: ImageReference) -> Self {
        self.image = Some(value);
        self
    }

    pub fn audio(mut self, value: AudioReference) -> Self {
        self.audio = Some(value);
        self
    }

    pub fn resolution(mut self, value: CreatifyAurora2RequestResolution) -> Self {
        self.resolution = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreatifyAurora2Request`].
    /// This method will fail if any of the following fields are not set:
    /// - [`image`](CreatifyAurora2RequestBuilder::image)
    /// - [`audio`](CreatifyAurora2RequestBuilder::audio)
    pub fn build(self) -> Result<CreatifyAurora2Request, BuildError> {
        Ok(CreatifyAurora2Request {
            webhook: self.webhook,
            image: self
                .image
                .ok_or_else(|| BuildError::missing_field("image"))?,
            audio: self
                .audio
                .ok_or_else(|| BuildError::missing_field("audio"))?,
            resolution: self.resolution,
        })
    }
}
