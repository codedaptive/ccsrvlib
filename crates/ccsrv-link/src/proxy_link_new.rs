//! `ProxyLink::new`.

use super::{LinkState, LinkStatus, ProxyLink};
use ccsrv_identity::ToolId;
use ccsrv_sessions::LineHandler;
use std::io::Write;
use std::sync::mpsc::channel;
use std::sync::{Arc, Condvar, Mutex, Weak};

impl ProxyLink {
    /// A proxy still connecting, writing to `out` and answering the handshake and the listings with `local`.
    /// Its offline worker starts here: it answers each queued line in order and ends once the queue's sender
    /// is dropped (`close`, or the proxy itself going away).
    pub fn new(tool: &ToolId, local: impl LineHandler + 'static, out: Box<dyn Write + Send>) -> Arc<ProxyLink> {
        let tool = *tool;
        Arc::new_cyclic(|weak: &Weak<ProxyLink>| {
            let (offline, queued) = channel::<String>();
            let link = weak.clone();
            let worker = std::thread::spawn(move || {
                for line in queued {
                    match link.upgrade() {
                        Some(link) => link.serve_offline(&line),
                        None => return,
                    }
                }
            });
            ProxyLink {
                state: Mutex::new(LinkState {
                    status: LinkStatus::Connecting,
                    pending: Vec::new(),
                    init_id: None,
                    inflight: Vec::new(),
                    init_line: None,
                    offline,
                    why: String::new(),
                    closed: false,
                }),
                changed: Condvar::new(),
                out: Mutex::new(out),
                tool,
                local: Box::new(local),
                offline_worker: Mutex::new(Some(worker)),
            }
        })
    }
}
