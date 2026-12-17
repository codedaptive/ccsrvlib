//! `ListenerReadiness` for a TCP listener on Windows.
//!
//! Uses `unsafe` twice: WinSock's `WSAPoll`, since std has no bounded wait for listener readiness, and
//! `WSAGetLastError` to read why it failed.

use super::ListenerReadiness;
use std::io;
use std::net::TcpListener;
use std::os::windows::io::AsRawSocket;
use windows_sys::Win32::Networking::WinSock::{
    WSAGetLastError, WSAPoll, POLLRDNORM, SOCKET, SOCKET_ERROR, WSAPOLLFD,
};

impl ListenerReadiness for TcpListener {
    /// Polls the socket for a pending connection. As on unix, a wake with an error condition but no connection
    /// is an error, so the caller pauses before polling again.
    fn readable_within(&self, timeout_ms: i32) -> io::Result<bool> {
        let mut readiness = WSAPOLLFD {
            fd: self.as_raw_socket() as SOCKET,
            events: POLLRDNORM,
            revents: 0,
        };
        // SAFETY: readiness is one initialized WSAPOLLFD, and self owns its live socket throughout the call.
        match unsafe { WSAPoll(&mut readiness, 1, timeout_ms) } {
            // SAFETY: WSAGetLastError only reads this thread's last WinSock error.
            SOCKET_ERROR => Err(io::Error::from_raw_os_error(unsafe { WSAGetLastError() })),
            0 => Ok(false),
            _ if readiness.revents & POLLRDNORM != 0 => Ok(true),
            _ => Err(io::Error::other(
                "the listener woke with an error condition and no connection",
            )),
        }
    }
}
