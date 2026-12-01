pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SipColdConferenceTransferConfigOutput {
    /// Custom SIP headers to include when transferring the call. Each header can be either a static value or a dynamic variable reference.
    #[serde(default)]
    pub custom_sip_headers: Vec<SipColdConferenceTransferConfigOutputCustomSipHeadersItem>,
    pub transfer_destination: SipColdConferenceTransferConfigOutputTransferDestination,
}

impl SipColdConferenceTransferConfigOutput {
    pub fn builder() -> SipColdConferenceTransferConfigOutputBuilder {
        <SipColdConferenceTransferConfigOutputBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SipColdConferenceTransferConfigOutputBuilder {
    custom_sip_headers: Option<Vec<SipColdConferenceTransferConfigOutputCustomSipHeadersItem>>,
    transfer_destination: Option<SipColdConferenceTransferConfigOutputTransferDestination>,
}

impl SipColdConferenceTransferConfigOutputBuilder {
    pub fn custom_sip_headers(
        mut self,
        value: Vec<SipColdConferenceTransferConfigOutputCustomSipHeadersItem>,
    ) -> Self {
        self.custom_sip_headers = Some(value);
        self
    }

    pub fn transfer_destination(
        mut self,
        value: SipColdConferenceTransferConfigOutputTransferDestination,
    ) -> Self {
        self.transfer_destination = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SipColdConferenceTransferConfigOutput`].
    /// This method will fail if any of the following fields are not set:
    /// - [`custom_sip_headers`](SipColdConferenceTransferConfigOutputBuilder::custom_sip_headers)
    /// - [`transfer_destination`](SipColdConferenceTransferConfigOutputBuilder::transfer_destination)
    pub fn build(self) -> Result<SipColdConferenceTransferConfigOutput, BuildError> {
        Ok(SipColdConferenceTransferConfigOutput {
            custom_sip_headers: self
                .custom_sip_headers
                .ok_or_else(|| BuildError::missing_field("custom_sip_headers"))?,
            transfer_destination: self
                .transfer_destination
                .ok_or_else(|| BuildError::missing_field("transfer_destination"))?,
        })
    }
}
