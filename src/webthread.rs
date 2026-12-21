//! Web thread adapter: `std::thread::spawn` panics on
//! wasm32-unknown-unknown (single thread, no workers wired), and
//! upstream spawns ~90 background threads. Their closures are
//! mostly blocking worker loops (recv/sleep) that would freeze or
//! abort the tab if run on the UI thread, so they are not run:
//! the feature behind each is inert in the browser instead of
//! taking the whole app down. One-shot startup work that matters
//! is done inline at its call site (see theme::installed_fonts).

use std::sync::atomic::{AtomicBool, Ordering};

pub struct JoinHandle<T>(std::marker::PhantomData<T>);

impl<T> JoinHandle<T> {
    pub fn join(self) -> std::thread::Result<T> {
        Err(Box::new("web: thread never ran"))
    }
    pub fn is_finished(&self) -> bool {
        true
    }
}

pub fn spawn<F, T>(f: F) -> JoinHandle<T>
where
    F: FnOnce() -> T,
{
    drop(f);
    static SAID: AtomicBool = AtomicBool::new(false);
    if !SAID.swap(true, Ordering::Relaxed) {
        log::warn!("web: background threads are inert in the browser");
    }
    JoinHandle(std::marker::PhantomData)
}

/// `std::thread::sleep` panics on wasm32-unknown-unknown. The
/// browser paces frames itself; worker loops using this are inert.
pub fn sleep(_dur: std::time::Duration) {}
