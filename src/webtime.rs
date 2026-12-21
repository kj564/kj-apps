//! Web clock adapter: `std::time::Instant::now()` and
//! `SystemTime::now()` panic on wasm32-unknown-unknown (no std clock),
//! and upstream calls them ~480 times. `Instant` here is the same API
//! over `performance.now()`; `system_now()` builds a std `SystemTime`
//! from `Date.now()` so it still crosses fs APIs unchanged.

use std::ops::{Add, AddAssign, Sub, SubAssign};
use std::time::Duration;

fn perf_ms() -> f64 {
    web_sys::window()
        .and_then(|w| w.performance())
        .map(|p| p.now())
        .unwrap_or_else(js_sys::Date::now)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Instant(Duration);

impl Instant {
    pub fn now() -> Self {
        Self(Duration::from_secs_f64((perf_ms() / 1000.0).max(0.0)))
    }
    pub fn elapsed(&self) -> Duration {
        Self::now().saturating_duration_since(*self)
    }
    pub fn duration_since(&self, earlier: Instant) -> Duration {
        self.checked_duration_since(earlier).expect("earlier instant is later")
    }
    pub fn saturating_duration_since(&self, earlier: Instant) -> Duration {
        self.0.saturating_sub(earlier.0)
    }
    pub fn checked_duration_since(&self, earlier: Instant) -> Option<Duration> {
        self.0.checked_sub(earlier.0)
    }
    pub fn checked_add(&self, dur: Duration) -> Option<Instant> {
        self.0.checked_add(dur).map(Instant)
    }
    pub fn checked_sub(&self, dur: Duration) -> Option<Instant> {
        self.0.checked_sub(dur).map(Instant)
    }
}

impl Add<Duration> for Instant {
    type Output = Instant;
    fn add(self, dur: Duration) -> Instant {
        Instant(self.0 + dur)
    }
}
impl Sub<Duration> for Instant {
    type Output = Instant;
    fn sub(self, dur: Duration) -> Instant {
        Instant(self.0.checked_sub(dur).expect("instant underflow"))
    }
}
impl Sub<Instant> for Instant {
    type Output = Duration;
    fn sub(self, earlier: Instant) -> Duration {
        self.duration_since(earlier)
    }
}
impl AddAssign<Duration> for Instant {
    fn add_assign(&mut self, dur: Duration) {
        self.0 += dur;
    }
}
impl SubAssign<Duration> for Instant {
    fn sub_assign(&mut self, dur: Duration) {
        *self = *self - dur;
    }
}

/// `SystemTime::now()` for the browser (see module note).
pub fn system_now() -> std::time::SystemTime {
    std::time::UNIX_EPOCH + Duration::from_millis(js_sys::Date::now().max(0.0) as u64)
}

/// Async sleep on `setTimeout` (tokio's time driver needs std Instant).
pub async fn sleep(dur: Duration) {
    let ms = dur.as_millis().min(i32::MAX as u128) as i32;
    if ms <= 0 {
        // Still yield once so callers' loops don't spin the tab.
        let _ = wasm_bindgen_futures::JsFuture::from(js_sys::Promise::resolve(&wasm_bindgen::JsValue::NULL)).await;
        return;
    }
    let promise = js_sys::Promise::new(&mut |resolve, _reject| {
        let cb = wasm_bindgen::closure::Closure::once_into_js(move || {
            let _ = resolve.call0(&wasm_bindgen::JsValue::NULL);
        });
        if let Some(win) = web_sys::window() {
            let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(
                cb.unchecked_ref(),
                ms,
            );
        }
    });
    let _ = wasm_bindgen_futures::JsFuture::from(promise).await;
}

use wasm_bindgen::JsCast;
