//! WIF failures; the categories come from the client behavior spec and match every SDK.

use std::fmt;

/// What kind of WIF failure happened; branch on this, never on the message.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Category {
    ConfigInvalid,
    SourceTokenUnavailable,
    ExchangeRejected,
    ExchangeUnavailable,
    TokenRejected,
}

impl Category {
    /// The spec's name for the category, such as `config_invalid`.
    pub fn as_str(self) -> &'static str {
        match self {
            Category::ConfigInvalid => "config_invalid",
            Category::SourceTokenUnavailable => "source_token_unavailable",
            Category::ExchangeRejected => "exchange_rejected",
            Category::ExchangeUnavailable => "exchange_unavailable",
            Category::TokenRejected => "token_rejected",
        }
    }
}

impl fmt::Display for Category {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A workload identity federation failure.
///
/// A failure while sending a request reaches the caller inside [`crate::ApiError::Executor`];
/// [`WorkloadIdentityError::find`] gets it back.
#[derive(Debug, Clone)]
pub struct WorkloadIdentityError {
    category: Category,
    message: String,
    oauth_error: Option<String>,
    oauth_error_description: Option<String>,
    permanent: bool,
}

impl WorkloadIdentityError {
    pub fn category(&self) -> Category {
        self.category
    }

    /// The exchange's OAuth `error`, on `exchange_rejected` only.
    pub fn oauth_error(&self) -> Option<&str> {
        self.oauth_error.as_deref()
    }

    /// The exchange's OAuth `error_description`, on `exchange_rejected` only.
    pub fn oauth_error_description(&self) -> Option<&str> {
        self.oauth_error_description.as_deref()
    }

    /// The WIF failure an [`crate::ApiError`] carries, if it carries one.
    pub fn find(error: &crate::ApiError) -> Option<&WorkloadIdentityError> {
        match error {
            crate::ApiError::Executor(inner) => inner.downcast_ref::<WorkloadIdentityError>(),
            _ => None,
        }
    }

    /// Whether retrying the attempt that failed is pointless.
    pub(crate) fn is_permanent(&self) -> bool {
        self.category == Category::ConfigInvalid || self.permanent
    }

    fn of(category: Category, cause: impl fmt::Display, permanent: bool) -> Self {
        Self {
            category,
            message: format!("ElevenLabs WIF {}: {cause}", category.as_str()),
            oauth_error: None,
            oauth_error_description: None,
            permanent,
        }
    }

    pub(crate) fn config_invalid(cause: impl fmt::Display) -> Self {
        Self::of(Category::ConfigInvalid, cause, true)
    }

    pub(crate) fn source_unavailable(cause: impl fmt::Display) -> Self {
        Self::of(Category::SourceTokenUnavailable, cause, false)
    }

    /// A source_token_unavailable that no retry can fix, such as an unset variable or a refused URL.
    pub(crate) fn source_misconfigured(cause: impl fmt::Display) -> Self {
        Self::of(Category::SourceTokenUnavailable, cause, true)
    }

    pub(crate) fn exchange_unavailable(cause: impl fmt::Display) -> Self {
        Self::of(Category::ExchangeUnavailable, cause, false)
    }

    pub(crate) fn token_rejected(cause: impl fmt::Display) -> Self {
        Self::of(Category::TokenRejected, cause, false)
    }

    pub(crate) fn exchange_rejected(
        message: String,
        error: Option<String>,
        description: Option<String>,
    ) -> Self {
        Self {
            category: Category::ExchangeRejected,
            message,
            oauth_error: error,
            oauth_error_description: description,
            permanent: false,
        }
    }
}

impl fmt::Display for WorkloadIdentityError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for WorkloadIdentityError {}

impl From<WorkloadIdentityError> for crate::ApiError {
    fn from(e: WorkloadIdentityError) -> Self {
        crate::ApiError::Executor(Box::new(e))
    }
}

/// Names the kind of transport failure only: reqwest errors carry URLs, which must not reach messages.
pub(crate) fn describe_http_error(e: &reqwest::Error) -> &'static str {
    if e.is_timeout() {
        "timed out"
    } else {
        "request failed"
    }
}
