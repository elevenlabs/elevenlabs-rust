#[allow(unused_imports)]
use crate::api::types::*;
use crate::core::RequestOptions;

impl super::ApiClient {
    ///
    /// # Arguments
    ///
    /// * `ticket_id`
    /// * `options` - Per-call overrides
    ///
    /// # Returns
    ///
    /// No content is returned by this endpoint.
    pub async fn delete_v_1_support_tickets_by_ticket_id(
        &self,
        ticket_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<(), crate::error::ApiError> {
        let url = format!("/v1/support/tickets/{}", ticket_id);

        let mut request = self.http_client.delete(url);
        if let Some(opts) = &options {
            for (key, value) in &opts.additional_headers {
                request = request.header(key.as_str(), value.as_str());
            }
            for (key, value) in &opts.additional_query_params {
                request = request.query(&[(key.as_str(), value.as_str())]);
            }
            if let Some(timeout_seconds) = opts.timeout_seconds {
                request = request.timeout(std::time::Duration::from_secs(timeout_seconds));
            }
        }
        let config = self.config.get_fern_root__config();
        let config = match &options {
            Some(opts) if opts.token.is_some() || opts.api_key.is_some() => {
                let mut overridden = config.clone();
                if let Some(api_key) = &opts.api_key {
                    overridden.api_key = Some(api_key.clone());
                }
                overridden
            }
            _ => config,
        };
        for (key, value) in &config.custom_headers {
            request = request.header(key.as_str(), value.as_str());
        }
        request = crate::core::HttpClient::apply_identification_headers(
            request,
            &config,
            options.as_ref(),
        );
        request = crate::core::auth::apply_auth(&config, request, true);

        let response = self
            .http_client
            .send_with_retry(request, options.as_ref())
            .await?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let body = response.text().await.unwrap_or_default();
            return Err(crate::error::ApiError::from_response(
                status,
                Some(body.as_str()),
            ));
        }

        let _ = response;
        Ok(())
    }
}
