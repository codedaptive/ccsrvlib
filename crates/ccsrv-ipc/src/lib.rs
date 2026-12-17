//! The server's local connection: a Unix socket on unix and a named pipe on Windows (fork
//! src/mcp/daemon-paths.ts:108-114). On unix the names are aliases of std's Unix socket types; on Windows they
//! are the named pipe types in `windows`, with the same methods the server and its clients call.

pub use ccsrv_local::*;
pub use ccsrv_pipes::pipe_name;
pub use ccsrv_ready::*;
