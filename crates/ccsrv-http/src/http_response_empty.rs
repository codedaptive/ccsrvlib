//! `HttpResponse::empty`.

use super::HttpResponse;

impl HttpResponse {
    /// A response with `status`, no header fields and no body: every refusal the transport answers, its `202`
    /// and a `DELETE`'s `200`.
    pub fn empty(status: u16) -> HttpResponse {
        HttpResponse {
            status,
            headers: Vec::new(),
            body: Vec::new(),
        }
    }
}
