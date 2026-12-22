//! Platform-independent browser state and command types.

use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_TAB_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct TabId(u64);

impl TabId {
    pub fn new() -> Self {
        Self(NEXT_TAB_ID.fetch_add(1, Ordering::Relaxed))
    }
}

impl Default for TabId {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum NavigationState {
    Empty,
    Loading {
        generation: u64,
        requested_url: String,
    },
    Committed {
        generation: u64,
        url: String,
        title: Option<String>,
    },
    Failed {
        generation: u64,
        url: String,
        reason: String,
    },
    Crashed,
    Closed,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum NavigationCommand {
    Navigate {
        tab_id: TabId,
        generation: u64,
        input: String,
    },
    Back {
        tab_id: TabId,
    },
    Forward {
        tab_id: TabId,
    },
    Reload {
        tab_id: TabId,
    },
    Stop {
        tab_id: TabId,
    },
    Close {
        tab_id: TabId,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum NavigationEvent {
    Started {
        tab_id: TabId,
        generation: u64,
        url: String,
    },
    Committed {
        tab_id: TabId,
        generation: u64,
        url: String,
        title: Option<String>,
    },
    Failed {
        tab_id: TabId,
        generation: u64,
        url: String,
        reason: String,
    },
    Crashed {
        tab_id: TabId,
    },
}

/// Accept only web URLs in the prototype. External protocols require a later explicit policy.
pub fn validate_web_url(input: &str) -> Result<&str, &'static str> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err("Address is empty");
    }
    let lower = trimmed.to_ascii_lowercase();
    if lower.starts_with("https://") || lower.starts_with("http://") {
        Ok(trimmed)
    } else {
        Err("Only HTTP and HTTPS URLs are supported in the prototype")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_http_and_https() {
        assert_eq!(
            validate_web_url("https://example.com"),
            Ok("https://example.com")
        );
        assert_eq!(
            validate_web_url("http://example.com"),
            Ok("http://example.com")
        );
    }

    #[test]
    fn rejects_empty_and_unsupported_schemes() {
        assert!(validate_web_url("  ").is_err());
        assert!(validate_web_url("file:///etc/passwd").is_err());
        assert!(validate_web_url("javascript:alert(1)").is_err());
    }
}
