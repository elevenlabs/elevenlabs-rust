pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateMtlsAuthRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_certificate: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ca_certificate: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key_passphrase: Option<String>,
}

impl UpdateMtlsAuthRequest {
    pub fn builder() -> UpdateMtlsAuthRequestBuilder {
        <UpdateMtlsAuthRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateMtlsAuthRequestBuilder {
    provider: Option<String>,
    client_certificate: Option<String>,
    client_key: Option<String>,
    ca_certificate: Option<String>,
    key_passphrase: Option<String>,
}

impl UpdateMtlsAuthRequestBuilder {
    pub fn provider(mut self, value: impl Into<String>) -> Self {
        self.provider = Some(value.into());
        self
    }

    pub fn client_certificate(mut self, value: impl Into<String>) -> Self {
        self.client_certificate = Some(value.into());
        self
    }

    pub fn client_key(mut self, value: impl Into<String>) -> Self {
        self.client_key = Some(value.into());
        self
    }

    pub fn ca_certificate(mut self, value: impl Into<String>) -> Self {
        self.ca_certificate = Some(value.into());
        self
    }

    pub fn key_passphrase(mut self, value: impl Into<String>) -> Self {
        self.key_passphrase = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdateMtlsAuthRequest`].
    pub fn build(self) -> Result<UpdateMtlsAuthRequest, BuildError> {
        Ok(UpdateMtlsAuthRequest {
            provider: self.provider,
            client_certificate: self.client_certificate,
            client_key: self.client_key,
            ca_certificate: self.ca_certificate,
            key_passphrase: self.key_passphrase,
        })
    }
}
