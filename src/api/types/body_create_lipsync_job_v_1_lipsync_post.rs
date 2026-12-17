pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BodyCreateLipsyncJobV1LipsyncPost {
    /// The video to lipsync, of at most 3 GiB and 60 minutes. Provide this or `video_url`, not both.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video_file: Option<Vec<u8>>,
    /// Public HTTP(S) URL the video is fetched from server-side, subject to the same limits as `video_file`. Provide this or `video_file`, not both.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video_url: Option<String>,
    /// Optional audio to lipsync the video to, replacing its own audio track: an audio file, or a video file whose audio track is used, of at most 3 GiB. It must not be longer than the video. Provide at most one of this or `audio_url`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_file: Option<Vec<u8>>,
    /// Public HTTP(S) URL of optional audio to lipsync the video to, fetched server-side, subject to the same limits as `audio_file`. Provide at most one of this or `audio_file`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_url: Option<String>,
    /// Identifier of the lipsync model to use.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model_id: Option<BodyCreateLipsyncJobV1LipsyncPostModelId>,
    /// Optional free-form string (at most 500 characters) to identify the job on your end. Stored and echoed back verbatim; it does not affect the lipsync.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference: Option<String>,
    /// The name sent with the file; when unset the part is named after its field.
    #[serde(skip)]
    pub video_file_file_name: Option<String>,
    /// The name sent with the file; when unset the part is named after its field.
    #[serde(skip)]
    pub audio_file_file_name: Option<String>,
}

impl BodyCreateLipsyncJobV1LipsyncPost {
    pub fn builder() -> BodyCreateLipsyncJobV1LipsyncPostBuilder {
        <BodyCreateLipsyncJobV1LipsyncPostBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BodyCreateLipsyncJobV1LipsyncPostBuilder {
    video_file: Option<Vec<u8>>,
    video_url: Option<String>,
    audio_file: Option<Vec<u8>>,
    audio_url: Option<String>,
    model_id: Option<BodyCreateLipsyncJobV1LipsyncPostModelId>,
    reference: Option<String>,
    video_file_file_name: Option<String>,
    audio_file_file_name: Option<String>,
}

impl BodyCreateLipsyncJobV1LipsyncPostBuilder {
    pub fn video_file(mut self, value: Vec<u8>) -> Self {
        self.video_file = Some(value);
        self
    }

    pub fn video_url(mut self, value: impl Into<String>) -> Self {
        self.video_url = Some(value.into());
        self
    }

    pub fn audio_file(mut self, value: Vec<u8>) -> Self {
        self.audio_file = Some(value);
        self
    }

    pub fn audio_url(mut self, value: impl Into<String>) -> Self {
        self.audio_url = Some(value.into());
        self
    }

    pub fn model_id(mut self, value: BodyCreateLipsyncJobV1LipsyncPostModelId) -> Self {
        self.model_id = Some(value);
        self
    }

    pub fn reference(mut self, value: impl Into<String>) -> Self {
        self.reference = Some(value.into());
        self
    }

    pub fn video_file_file_name(mut self, value: impl Into<String>) -> Self {
        self.video_file_file_name = Some(value.into());
        self
    }

    pub fn audio_file_file_name(mut self, value: impl Into<String>) -> Self {
        self.audio_file_file_name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`BodyCreateLipsyncJobV1LipsyncPost`].
    pub fn build(self) -> Result<BodyCreateLipsyncJobV1LipsyncPost, BuildError> {
        Ok(BodyCreateLipsyncJobV1LipsyncPost {
            video_file: self.video_file,
            video_url: self.video_url,
            audio_file: self.audio_file,
            audio_url: self.audio_url,
            model_id: self.model_id,
            reference: self.reference,
            video_file_file_name: self.video_file_file_name,
            audio_file_file_name: self.audio_file_file_name,
        })
    }
}

impl BodyCreateLipsyncJobV1LipsyncPost {
    pub fn to_multipart(self) -> reqwest::multipart::Form {
        let mut form = reqwest::multipart::Form::new();
        if let Some(value) = self.video_file {
            form = form.part("video_file", {
                let file_name = self
                    .video_file_file_name
                    .unwrap_or_else(|| "video_file".to_string());
                let mime = mime_guess::from_path(&file_name).first_or_octet_stream();
                reqwest::multipart::Part::bytes(value)
                    .file_name(file_name)
                    .mime_str(mime.as_ref())
                    .expect("a guessed MIME type is valid")
            });
        }
        if let Some(value) = self.video_url {
            form = form.text("video_url", value.to_string());
        }
        if let Some(value) = self.audio_file {
            form = form.part("audio_file", {
                let file_name = self
                    .audio_file_file_name
                    .unwrap_or_else(|| "audio_file".to_string());
                let mime = mime_guess::from_path(&file_name).first_or_octet_stream();
                reqwest::multipart::Part::bytes(value)
                    .file_name(file_name)
                    .mime_str(mime.as_ref())
                    .expect("a guessed MIME type is valid")
            });
        }
        if let Some(value) = self.audio_url {
            form = form.text("audio_url", value.to_string());
        }
        if let Some(value) = self.model_id {
            form = form.text("model_id", value.to_string());
        }
        if let Some(value) = self.reference {
            form = form.text("reference", value.to_string());
        }
        form
    }
}
