//! Reads and writes the lines of a local session (the hellos and the stop request and reply) and compares releases.

mod exchange_hello;
mod is_older_release;
mod is_stop_reply;
#[cfg(test)]
mod is_stop_reply_tests;
mod max_hello_line_bytes;
mod read_client_hello;
mod read_server_hello;
mod server_connect;
mod server_hello;
mod server_stop_method;
mod stop_reply_line;
#[cfg(test)]
mod stop_reply_line_tests;
mod stop_request_id;
#[cfg(test)]
mod stop_request_id_tests;
mod stop_request_line;
#[cfg(test)]
mod stop_request_line_tests;
pub use exchange_hello::exchange_hello;
pub use is_older_release::is_older_release;
pub use is_stop_reply::is_stop_reply;
pub use max_hello_line_bytes::MAX_HELLO_LINE_BYTES;
pub use read_client_hello::read_client_hello;
pub use read_server_hello::read_server_hello;
pub use server_connect::ServerConnect;
pub use server_hello::ServerHello;
pub use server_stop_method::SERVER_STOP_METHOD;
pub use stop_reply_line::stop_reply_line;
pub use stop_request_id::stop_request_id;
pub use stop_request_line::stop_request_line;

use ccsrv_identity::ToolId;
