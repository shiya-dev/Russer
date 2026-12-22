//! Narrow engine boundary. Concrete platform backend is intentionally not selected yet.

use russer_core::{NavigationCommand, NavigationEvent, TabId};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EngineError {
    NotInitialized,
    UnsupportedOperation(&'static str),
    InvalidInput(&'static str),
    Backend(String),
}

/// Engine implementations must return owned events; raw engine handles never cross this API.
pub trait BrowserEngine {
    fn create_view(&mut self, tab_id: TabId) -> Result<(), EngineError>;
    fn execute(&mut self, command: NavigationCommand) -> Result<(), EngineError>;
    fn poll_event(&mut self) -> Option<NavigationEvent>;
    fn close_view(&mut self, tab_id: TabId) -> Result<(), EngineError>;
}
