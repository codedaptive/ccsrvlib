//! A `HostDaemon`'s clients, stop flag, adopted threads and install-change watch.

use super::{reap_dead_clients, ConnectionHandler, HostDaemon};
use ccsrv_process::is_process_alive;
use ccsrv_ready::lock_ignoring_poison;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Duration;

impl<H: ConnectionHandler> HostDaemon<H> {
    /// How many connections are being served.
    pub fn client_count(&self) -> usize {
        lock_ignoring_poison(&self.clients).len()
    }

    /// Closes the connections whose launcher or host has exited (`reap_dead_clients`).
    pub fn reap_dead_clients(&self, is_alive: &dyn Fn(u32) -> bool) -> usize {
        reap_dead_clients(&self.tool, &self.clients, is_alive)
    }

    /// Reaps dead clients every `every` until the server stops.
    pub fn sweep_dead_clients_every(&self, every: Duration) {
        let (clients, stopping, tool) = (self.clients.clone(), self.stopping.clone(), self.tool);
        std::thread::spawn(move || {
            while !stopping.load(Ordering::SeqCst) {
                std::thread::sleep(every);
                reap_dead_clients(&tool, &clients, &is_process_alive);
            }
        });
    }

    /// Asks `changed` every `every` whether the install changed; the first reason it gives is recorded (unless
    /// the server is stopping) and the watch ends.
    pub fn check_install_every(&self, every: Duration, changed: impl Fn() -> Option<String> + Send + 'static) {
        let (install_change, stopping) = (self.install_change.clone(), self.stopping.clone());
        std::thread::spawn(move || loop {
            std::thread::sleep(every);
            if stopping.load(Ordering::SeqCst) {
                return;
            }
            if let Some(reason) = changed() {
                let mut recorded = lock_ignoring_poison(&install_change);
                if recorded.is_none() && !stopping.load(Ordering::SeqCst) {
                    *recorded = Some(reason);
                }
                return;
            }
        });
    }

    /// The install change recorded, if any.
    pub fn install_change(&self) -> Option<String> {
        lock_ignoring_poison(&self.install_change).clone()
    }

    /// The stop flag, for the tool's own loops.
    pub fn stopping(&self) -> Arc<AtomicBool> {
        self.stopping.clone()
    }

    /// Whether a stop has begun.
    pub fn is_stopping(&self) -> bool {
        self.stopping.load(Ordering::SeqCst)
    }

    /// A thread of the tool's that `finish_stop` joins.
    pub fn adopt_thread(&self, thread: JoinHandle<()>) {
        lock_ignoring_poison(&self.threads).push(thread);
    }
}
