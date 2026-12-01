pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SipColdConferenceTransferConfigInput {
    /// Custom SIP headers to include when transferring the call. Each header can be either a static value or a dynamic variable reference.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_sip_headers: Option<Vec<SipColdConferenceTransferConfigInputCustomSipHeadersItem>>,
    pub transfer_destination: SipColdConferenceTransferConfigInputTransferDestination,
}

impl SipColdConferenceTransferConfigInput {
    pub fn builder() -> SipColdConferenceTransferConfigInputBuilder {
        <SipColdConferenceTransferConfigInputBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SipColdConferenceTransferConfigInputBuilder {
    custom_sip_headers: Option<Vec<SipColdConferenceTransferConfigInputCustomSipHeadersItem>>,
    transfer_destination: Option<SipColdConferenceTransferConfigInputTransferDestination>,
}

impl SipColdConferenceTransferConfigInputBuilder {
    pub fn custom_sip_headers(
        mut self,
        value: Vec<SipColdConferenceTransferConfigInputCustomSipHeadersItem>,
    ) -> Self {
        self.custom_sip_headers = Some(value);
        self
    }

    pub fn transfer_destination(
        mut self,
        value: SipColdConferenceTransferConfigInputTransferDestination,
    ) -> Self {
        self.transfer_destination = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SipColdConferenceTransferConfigInput`].
    /// This method will fail if any of the following fields are not set:
    /// - [`transfer_destination`](SipColdConferenceTransferConfigInputBuilder::transfer_destination)
    pub fn build(self) -> Result<SipColdConferenceTransferConfigInput, BuildError> {
        Ok(SipColdConferenceTransferConfigInput {
            custom_sip_headers: self.custom_sip_headers,
            transfer_destination: self
                .transfer_destination
                .ok_or_else(|| BuildError::missing_field("transfer_destination"))?,
        })
    }
}
