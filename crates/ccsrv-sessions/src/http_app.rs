//! What a tool gives the HTTP transport.

use super::LineHandler;

/// A tool's side of MCP over HTTP: the session an `initialize` POST opens, scoped by the request's headers as
/// the tool decides, and the activity stamp each request makes.
pub trait HttpApp: Send + Sync + 'static {
    type Session: LineHandler + 'static;

    /// The session for an `initialize` POST with `headers` (name, value).
    fn open_session(&self, headers: &[(String, String)]) -> Self::Session;

    /// Called once for every request read, before it is answered.
    fn touch(&self) {}
}
