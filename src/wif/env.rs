//! The environment WIF reads; tests replace it for their own thread.

/// A non-empty variable, as UTF-8.
pub(crate) fn var(name: &str) -> Option<String> {
    #[cfg(test)]
    if let Some(value) = OVERRIDE.with(|o| o.borrow().as_ref().map(|m| m.get(name).cloned())) {
        return value.filter(|v| !v.is_empty());
    }
    std::env::var(name).ok().filter(|v| !v.is_empty())
}

pub(crate) fn var_or(name: &str, default: &str) -> String {
    var(name).unwrap_or_else(|| default.to_string())
}

#[cfg(test)]
thread_local! {
    static OVERRIDE: std::cell::RefCell<Option<std::collections::HashMap<String, String>>> =
        const { std::cell::RefCell::new(None) };
}

/// Replaces the environment WIF sees on this thread; `None` restores the process's own.
#[cfg(test)]
pub(crate) fn set_override(env: Option<std::collections::HashMap<String, String>>) {
    OVERRIDE.with(|o| *o.borrow_mut() = env);
}
