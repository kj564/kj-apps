//! Web adapters for native-only crates upstream uses, so the upstream
//! modules that call them compile verbatim for wasm32. Each shim keeps
//! the exact API surface upstream touches and is inert in the browser:
//! Discord IPC, mDNS speaker discovery, Cast TLS, xz unpacking, the
//! system file picker, the webview sign-in windows, SQLite history,
//! global hotkeys, media keys, tray icon, QuickJS, ONNX, H.264 and
//! raw WebSocket servers have no browser equivalent here; calls fail
//! or do nothing, which upstream already handles as "unavailable".
//! Nothing in this file is upstream code.

use std::path::PathBuf;

/// Synchronous file picker (rfd::FileDialog on native; rfd on wasm only
/// has the async dialog, and upstream calls it on a worker thread).
/// In the browser shell there is no path to hand back, so every pick
/// is cancelled.
#[derive(Default)]
pub struct FileDialog;

impl FileDialog {
    pub fn new() -> Self {
        Self
    }
    pub fn set_title(self, _title: impl Into<String>) -> Self {
        self
    }
    pub fn set_file_name(self, _name: impl Into<String>) -> Self {
        self
    }
    pub fn set_directory(self, _dir: impl Into<PathBuf>) -> Self {
        self
    }
    pub fn add_filter(self, _name: impl Into<String>, _extensions: &[&str]) -> Self {
        self
    }
    pub fn pick_file(self) -> Option<PathBuf> {
        None
    }
    pub fn pick_files(self) -> Option<Vec<PathBuf>> {
        None
    }
    pub fn pick_folder(self) -> Option<PathBuf> {
        None
    }
    pub fn save_file(self) -> Option<PathBuf> {
        None
    }
}

/// discord-rich-presence: IPC to a local Discord client.
pub mod discord_rich_presence {
    pub mod activity {
        #[derive(Clone, Copy)]
        pub enum ActivityType {
            Listening,
        }
        #[derive(Clone, Copy)]
        pub enum StatusDisplayType {
            Name,
            Details,
            State,
        }
        pub struct Button {
            _label: String,
            _url: String,
        }
        impl Button {
            pub fn new(label: impl Into<String>, url: impl Into<String>) -> Self {
                Self { _label: label.into(), _url: url.into() }
            }
        }
        #[derive(Default)]
        pub struct Assets;
        impl Assets {
            pub fn new() -> Self {
                Self
            }
            pub fn large_image(self, _v: impl Into<String>) -> Self {
                self
            }
            pub fn large_text(self, _v: impl Into<String>) -> Self {
                self
            }
            pub fn large_url(self, _v: impl Into<String>) -> Self {
                self
            }
            pub fn small_image(self, _v: impl Into<String>) -> Self {
                self
            }
            pub fn small_text(self, _v: impl Into<String>) -> Self {
                self
            }
        }
        #[derive(Default)]
        pub struct Timestamps;
        impl Timestamps {
            pub fn new() -> Self {
                Self
            }
            pub fn start(self, _v: i64) -> Self {
                self
            }
            pub fn end(self, _v: i64) -> Self {
                self
            }
        }
        pub struct Activity<'a> {
            _marker: std::marker::PhantomData<&'a ()>,
        }
        impl<'a> Activity<'a> {
            pub fn new() -> Self {
                Self { _marker: std::marker::PhantomData }
            }
            pub fn activity_type(self, _v: ActivityType) -> Self {
                self
            }
            pub fn status_display_type(self, _v: StatusDisplayType) -> Self {
                self
            }
            pub fn name(self, _v: impl Into<String>) -> Self {
                self
            }
            pub fn details(self, _v: impl Into<String>) -> Self {
                self
            }
            pub fn details_url(self, _v: impl Into<String>) -> Self {
                self
            }
            pub fn state(self, _v: impl Into<String>) -> Self {
                self
            }
            pub fn state_url(self, _v: impl Into<String>) -> Self {
                self
            }
            pub fn assets(self, _v: Assets) -> Self {
                self
            }
            pub fn timestamps(self, _v: Timestamps) -> Self {
                self
            }
            pub fn buttons(self, _v: Vec<Button>) -> Self {
                self
            }
        }
    }

    #[derive(Debug)]
    pub struct Error;
    impl std::fmt::Display for Error {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("Discord IPC is not available in the browser")
        }
    }
    impl std::error::Error for Error {}
    pub type Result<T> = std::result::Result<T, Error>;

    pub trait DiscordIpc {
        fn connect(&mut self) -> Result<()>;
        fn set_activity(&mut self, activity: activity::Activity<'_>) -> Result<()>;
        fn clear_activity(&mut self) -> Result<()>;
        fn recv(&mut self) -> Result<(u32, serde_json::Value)>;
        fn close(&mut self) -> Result<()>;
    }

    pub struct DiscordIpcClient {
        _id: String,
    }
    impl DiscordIpcClient {
        pub fn new(id: impl Into<String>) -> Self {
            Self { _id: id.into() }
        }
    }
    impl DiscordIpc for DiscordIpcClient {
        fn connect(&mut self) -> Result<()> {
            Err(Error)
        }
        fn set_activity(&mut self, _activity: activity::Activity<'_>) -> Result<()> {
            Err(Error)
        }
        fn clear_activity(&mut self) -> Result<()> {
            Err(Error)
        }
        fn recv(&mut self) -> Result<(u32, serde_json::Value)> {
            Err(Error)
        }
        fn close(&mut self) -> Result<()> {
            Ok(())
        }
    }
}

/// liblzma: xz decompression for the Node download.
pub mod liblzma {
    pub mod read {
        pub struct XzDecoder<R> {
            _inner: R,
        }
        impl<R> XzDecoder<R> {
            pub fn new(inner: R) -> Self {
                Self { _inner: inner }
            }
        }
        impl<R: std::io::Read> std::io::Read for XzDecoder<R> {
            fn read(&mut self, _buf: &mut [u8]) -> std::io::Result<usize> {
                Err(std::io::Error::new(std::io::ErrorKind::Unsupported, "xz is not available in the browser"))
            }
        }
    }
}

/// native-tls: the Chromecast control channel.
pub mod native_tls {
    #[derive(Debug)]
    pub struct Error;
    impl std::fmt::Display for Error {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("TLS sockets are not available in the browser")
        }
    }
    impl std::error::Error for Error {}
    pub type Result<T> = std::result::Result<T, Error>;

    #[derive(Default)]
    pub struct TlsConnectorBuilder;
    impl TlsConnectorBuilder {
        pub fn danger_accept_invalid_certs(&mut self, _v: bool) -> &mut Self {
            self
        }
        pub fn danger_accept_invalid_hostnames(&mut self, _v: bool) -> &mut Self {
            self
        }
        pub fn build(&self) -> Result<TlsConnector> {
            Ok(TlsConnector)
        }
    }

    pub struct TlsConnector;
    impl TlsConnector {
        pub fn builder() -> TlsConnectorBuilder {
            TlsConnectorBuilder
        }
        pub fn connect<S>(&self, _domain: &str, _stream: S) -> Result<TlsStream<S>> {
            Err(Error)
        }
    }

    pub struct TlsStream<S> {
        _inner: S,
    }
    impl<S> TlsStream<S> {
        pub fn get_ref(&self) -> &S {
            &self._inner
        }
        pub fn get_mut(&mut self) -> &mut S {
            &mut self._inner
        }
    }
    impl<S: std::io::Read> std::io::Read for TlsStream<S> {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            self._inner.read(buf)
        }
    }
    impl<S: std::io::Write> std::io::Write for TlsStream<S> {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            self._inner.write(buf)
        }
        fn flush(&mut self) -> std::io::Result<()> {
            self._inner.flush()
        }
    }
}

/// mdns-sd: AirPlay/Chromecast speaker discovery on the local network.
pub mod mdns_sd {
    use std::collections::{HashMap, HashSet};
    use std::net::Ipv4Addr;

    #[derive(Debug)]
    pub struct Error;
    impl std::fmt::Display for Error {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("mDNS is not available in the browser")
        }
    }
    impl std::error::Error for Error {}
    pub type Result<T> = std::result::Result<T, Error>;

    #[derive(Default)]
    pub struct TxtProperties {
        _map: HashMap<String, String>,
    }
    impl TxtProperties {
        pub fn get_property_val_str(&self, _key: &str) -> Option<&str> {
            None
        }
    }

    pub struct ServiceInfo {
        pub fullname: String,
        pub port: u16,
        pub txt_properties: TxtProperties,
    }
    impl ServiceInfo {
        pub fn get_addresses_v4(&self) -> HashSet<Ipv4Addr> {
            HashSet::new()
        }
    }

    pub enum ServiceEvent {
        ServiceResolved(Box<ServiceInfo>),
        ServiceRemoved(String, String),
    }

    pub struct Receiver {
        _rx: std::sync::mpsc::Receiver<ServiceEvent>,
    }
    impl Receiver {
        pub fn recv(&self) -> std::result::Result<ServiceEvent, std::sync::mpsc::RecvError> {
            self._rx.recv()
        }
    }

    #[derive(Clone)]
    pub struct ServiceDaemon;
    impl ServiceDaemon {
        pub fn new() -> Result<Self> {
            Err(Error)
        }
        pub fn browse(&self, _service: &str) -> Result<Receiver> {
            Err(Error)
        }
        pub fn shutdown(&self) -> Result<()> {
            Ok(())
        }
    }

    pub fn instance_name_unescaped(fullname: &str) -> String {
        fullname.to_owned()
    }
}

/// tokio::net stand-ins: raw TCP has no browser equivalent.
pub struct TcpStream;

impl TcpStream {
    pub async fn connect<A>(_addr: A) -> std::io::Result<Self> {
        Err(std::io::Error::new(std::io::ErrorKind::Unsupported, "TCP is not available in the browser"))
    }
}
impl tokio::io::AsyncRead for TcpStream {
    fn poll_read(self: std::pin::Pin<&mut Self>, _cx: &mut std::task::Context<'_>, _buf: &mut tokio::io::ReadBuf<'_>) -> std::task::Poll<std::io::Result<()>> {
        std::task::Poll::Ready(Err(std::io::Error::new(std::io::ErrorKind::Unsupported, "TCP is not available in the browser")))
    }
}
impl tokio::io::AsyncWrite for TcpStream {
    fn poll_write(self: std::pin::Pin<&mut Self>, _cx: &mut std::task::Context<'_>, _buf: &[u8]) -> std::task::Poll<std::io::Result<usize>> {
        std::task::Poll::Ready(Err(std::io::Error::new(std::io::ErrorKind::Unsupported, "TCP is not available in the browser")))
    }
    fn poll_flush(self: std::pin::Pin<&mut Self>, _cx: &mut std::task::Context<'_>) -> std::task::Poll<std::io::Result<()>> {
        std::task::Poll::Ready(Ok(()))
    }
    fn poll_shutdown(self: std::pin::Pin<&mut Self>, _cx: &mut std::task::Context<'_>) -> std::task::Poll<std::io::Result<()>> {
        std::task::Poll::Ready(Ok(()))
    }
}

pub struct TcpListener;

impl TcpListener {
    pub async fn bind<A>(_addr: A) -> std::io::Result<Self> {
        Err(std::io::Error::new(std::io::ErrorKind::Unsupported, "TCP is not available in the browser"))
    }
    pub async fn accept(&self) -> std::io::Result<(TcpStream, std::net::SocketAddr)> {
        Err(std::io::Error::new(std::io::ErrorKind::Unsupported, "TCP is not available in the browser"))
    }
    pub fn local_addr(&self) -> std::io::Result<std::net::SocketAddr> {
        Err(std::io::Error::new(std::io::ErrorKind::Unsupported, "TCP is not available in the browser"))
    }
}

/// tokio-tungstenite: raw WebSocket over TCP (Listen together, remote
/// control). The browser shell does not open these sockets.
pub mod tokio_tungstenite {
    pub mod tungstenite {
        #[derive(Debug)]
        pub enum Message {
            Text(String),
            Binary(Vec<u8>),
            Ping(Vec<u8>),
            Pong(Vec<u8>),
            Close(Option<()>),
            Frame(()),
        }
        impl Message {
            pub fn text<S: Into<String>>(s: S) -> Self {
                Message::Text(s.into())
            }
        }

        #[derive(Debug)]
        pub struct Error;
        impl std::fmt::Display for Error {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("WebSocket over TCP is not available in the browser")
            }
        }
        impl std::error::Error for Error {}
        impl From<std::io::Error> for Error {
            fn from(_: std::io::Error) -> Self {
                Error
            }
        }

        pub mod http {
            pub mod header {
                pub const ORIGIN: &str = "origin";
            }
            #[derive(Clone, Copy)]
            pub struct StatusCode(pub u16);
            impl StatusCode {
                pub const FORBIDDEN: Self = Self(403);
            }
            impl From<u16> for StatusCode {
                fn from(code: u16) -> Self {
                    Self(code)
                }
            }
            pub struct Response<T = ()> {
                pub status: StatusCode,
                pub body: T,
            }
            pub struct Builder {
                status: StatusCode,
            }
            impl<T> Response<T> {
                pub fn builder() -> Builder {
                    Builder { status: StatusCode(200) }
                }
            }
            impl Builder {
                pub fn status(mut self, status: impl Into<StatusCode>) -> Self {
                    self.status = status.into();
                    self
                }
                pub fn body<T>(self, body: T) -> Result<Response<T>, Error> {
                    Ok(Response { status: self.status, body })
                }
            }
            #[derive(Debug)]
            pub struct Error;
            impl std::fmt::Display for Error {
                fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                    f.write_str("http response error")
                }
            }
            impl std::error::Error for Error {}
        }

        pub mod handshake {
            pub mod server {
                use super::super::http;
                pub struct HeaderMap;
                impl HeaderMap {
                    pub fn contains_key(&self, _key: &str) -> bool {
                        false
                    }
                }
                pub struct Request;
                impl Request {
                    pub fn headers(&self) -> &HeaderMap {
                        static MAP: HeaderMap = HeaderMap;
                        &MAP
                    }
                }
                pub type Response = http::Response<()>;
                pub type ErrorResponse = http::Response<Option<String>>;
            }
        }

        pub mod protocol {
            #[derive(Default)]
            pub struct WebSocketConfig;
            impl WebSocketConfig {
                pub fn max_message_size(self, _v: Option<usize>) -> Self {
                    self
                }
                pub fn max_frame_size(self, _v: Option<usize>) -> Self {
                    self
                }
            }
        }
    }

    pub struct WebSocketStream<S> {
        _marker: std::marker::PhantomData<S>,
    }
    impl<S> futures_util::Stream for WebSocketStream<S> {
        type Item = Result<tungstenite::Message, tungstenite::Error>;
        fn poll_next(self: std::pin::Pin<&mut Self>, _cx: &mut std::task::Context<'_>) -> std::task::Poll<Option<Self::Item>> {
            std::task::Poll::Ready(None)
        }
    }
    impl<S> futures_util::Sink<tungstenite::Message> for WebSocketStream<S> {
        type Error = tungstenite::Error;
        fn poll_ready(self: std::pin::Pin<&mut Self>, _cx: &mut std::task::Context<'_>) -> std::task::Poll<Result<(), Self::Error>> {
            std::task::Poll::Ready(Ok(()))
        }
        fn start_send(self: std::pin::Pin<&mut Self>, _item: tungstenite::Message) -> Result<(), Self::Error> {
            Ok(())
        }
        fn poll_flush(self: std::pin::Pin<&mut Self>, _cx: &mut std::task::Context<'_>) -> std::task::Poll<Result<(), Self::Error>> {
            std::task::Poll::Ready(Ok(()))
        }
        fn poll_close(self: std::pin::Pin<&mut Self>, _cx: &mut std::task::Context<'_>) -> std::task::Poll<Result<(), Self::Error>> {
            std::task::Poll::Ready(Ok(()))
        }
    }

    pub async fn client_async_tls<S>(
        _url: &str,
        _stream: S,
    ) -> Result<(WebSocketStream<S>, tungstenite::handshake::server::Response), tungstenite::Error> {
        Err(tungstenite::Error)
    }

    pub async fn connect_async(
        _url: &str,
    ) -> Result<(WebSocketStream<crate::web_shims::TcpStream>, tungstenite::handshake::server::Response), tungstenite::Error> {
        Err(tungstenite::Error)
    }

    pub async fn accept_hdr_async_with_config<S, F>(
        _stream: S,
        _callback: F,
        _config: Option<tungstenite::protocol::WebSocketConfig>,
    ) -> Result<WebSocketStream<S>, tungstenite::Error>
    where
        F: FnOnce(
            &tungstenite::handshake::server::Request,
            tungstenite::handshake::server::Response,
        ) -> Result<tungstenite::handshake::server::Response, tungstenite::handshake::server::ErrorResponse>,
    {
        Err(tungstenite::Error)
    }
}

/// reqwest::Error::is_connect has no wasm equivalent; a fetch that
/// never reached the server is a request error there.
pub fn is_connect(e: &reqwest::Error) -> bool {
    #[cfg(not(target_arch = "wasm32"))]
    {
        e.is_connect()
    }
    #[cfg(target_arch = "wasm32")]
    {
        e.is_request()
    }
}

/// tokio, with spawn/spawn_blocking/Runtime accepting non-`Send`
/// futures: reqwest's wasm futures hold `Rc`s, so upstream's spawned
/// tasks are not `Send`, while tokio's spawn requires it even on a
/// current-thread runtime. wasm32-unknown-unknown here is
/// single-threaded, so wrapping the future as `Send` cannot actually
/// move it between threads. Everything else is real tokio, re-exported.
pub mod tokio {
    pub use ::tokio::{io, join, pin, select, sync, try_join};

    /// tokio::time over setTimeout/performance.now: the real time
    /// driver reads std Instant, which panics on wasm32-unknown.
    pub mod time {
        use std::future::Future;
        use std::pin::Pin;
        use std::task::{Context, Poll};
        use std::time::Duration;

        pub use crate::webtime::Instant;

        pub mod error {
            #[derive(Debug)]
            pub struct Elapsed(pub(crate) ());
            impl std::fmt::Display for Elapsed {
                fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                    f.write_str("deadline has elapsed")
                }
            }
            impl std::error::Error for Elapsed {}
        }
        pub use error::Elapsed;

        pub fn sleep(dur: Duration) -> impl Future<Output = ()> {
            crate::webtime::sleep(dur)
        }
        pub fn sleep_until(deadline: Instant) -> impl Future<Output = ()> {
            crate::webtime::sleep(deadline.saturating_duration_since(Instant::now()))
        }

        pub struct Timeout<F> {
            fut: Pin<Box<F>>,
            sleep: Pin<Box<dyn Future<Output = ()>>>,
        }
        impl<F: Future> Future for Timeout<F> {
            type Output = Result<F::Output, Elapsed>;
            fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
                if let Poll::Ready(v) = self.fut.as_mut().poll(cx) {
                    return Poll::Ready(Ok(v));
                }
                match self.sleep.as_mut().poll(cx) {
                    Poll::Ready(()) => Poll::Ready(Err(Elapsed(()))),
                    Poll::Pending => Poll::Pending,
                }
            }
        }
        pub fn timeout<F: Future>(dur: Duration, fut: F) -> Timeout<F> {
            Timeout { fut: Box::pin(fut), sleep: Box::pin(crate::webtime::sleep(dur)) }
        }
        pub fn timeout_at<F: Future>(deadline: Instant, fut: F) -> Timeout<F> {
            timeout(deadline.saturating_duration_since(Instant::now()), fut)
        }

        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum MissedTickBehavior {
            Burst,
            Delay,
            Skip,
        }
        pub struct Interval {
            period: Duration,
            next: Option<Instant>,
        }
        impl Interval {
            pub async fn tick(&mut self) -> Instant {
                let now = Instant::now();
                match self.next {
                    None => {
                        self.next = Some(now + self.period);
                        now
                    }
                    Some(at) => {
                        crate::webtime::sleep(at.saturating_duration_since(now)).await;
                        let done = Instant::now();
                        self.next = Some(done + self.period);
                        done
                    }
                }
            }
            pub fn set_missed_tick_behavior(&mut self, _b: MissedTickBehavior) {}
            pub fn period(&self) -> Duration {
                self.period
            }
        }
        pub fn interval(period: Duration) -> Interval {
            Interval { period, next: None }
        }
        pub fn interval_at(start: Instant, period: Duration) -> Interval {
            Interval { period, next: Some(start) }
        }
    }
    #[cfg(test)]
    pub use ::tokio::test;

    use std::future::Future;
    use std::pin::Pin;
    use std::task::{Context, Poll};

    /// A future asserted `Send` (see module note).
    pub struct SendFut<F>(pub F);
    // SAFETY: this target has one thread; the future is only ever
    // polled on it.
    unsafe impl<F> Send for SendFut<F> {}
    unsafe impl<F> Sync for SendFut<F> {}
    impl<F: Future> Future for SendFut<F> {
        type Output = F::Output;
        fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
            // SAFETY: the future is not moved out of the wrapper.
            unsafe { self.map_unchecked_mut(|s| &mut s.0) }.poll(cx)
        }
    }

    /// The runtime tasks land on when spawned outside one (the UI
    /// thread): the first runtime built (the backend's), driven by
    /// its tick loop. Real tokio would panic there; upstream spawns
    /// from worker threads, which the browser hasn't got.
    pub(crate) static GLOBAL: std::sync::OnceLock<::tokio::runtime::Handle> =
        std::sync::OnceLock::new();

    pub fn spawn<F>(fut: F) -> ::tokio::task::JoinHandle<F::Output>
    where
        F: Future + 'static,
        F::Output: Send + 'static,
    {
        match ::tokio::runtime::Handle::try_current() {
            Ok(_) => ::tokio::spawn(SendFut(fut)),
            Err(_) => match GLOBAL.get() {
                Some(h) => h.spawn(SendFut(fut)),
                None => {
                    // No runtime yet: make the driven one now.
                    let rt = runtime::Runtime::new().expect("tokio runtime");
                    let handle = rt.handle();
                    std::mem::forget(rt);
                    handle.spawn(SendFut(fut))
                }
            },
        }
    }

    pub mod task {
        pub use ::tokio::task::{JoinError, JoinHandle};
        use super::SendFut;
        use std::future::Future;

        pub fn spawn_blocking<F, T>(f: F) -> JoinHandle<T>
        where
            F: FnOnce() -> T + 'static,
            T: Send + 'static,
        {
            // No blocking pool in the browser: run it as a task. It
            // blocks the executor while it runs, as the work itself
            // (file reads that fail fast, parsing) is short here.
            super::spawn(async move { f() })
        }

        pub async fn yield_now() {
            ::tokio::task::yield_now().await
        }

        pub struct JoinSet<T> {
            handles: Vec<JoinHandle<T>>,
        }
        impl<T: 'static> JoinSet<T> {
            pub fn new() -> Self {
                Self { handles: Vec::new() }
            }
            pub fn spawn<F>(&mut self, fut: F) -> ::tokio::task::AbortHandle
            where
                F: Future<Output = T> + 'static,
                T: Send,
            {
                let handle = super::spawn(fut);
                let abort = handle.abort_handle();
                self.handles.push(handle);
                abort
            }
            pub async fn join_next(&mut self) -> Option<Result<T, JoinError>> {
                if self.handles.is_empty() {
                    return None;
                }
                Some(self.handles.remove(0).await)
            }
            pub async fn shutdown(&mut self) {
                for handle in self.handles.drain(..) {
                    handle.abort();
                    let _ = handle.await;
                }
            }
            pub fn abort_all(&mut self) {
                for handle in &self.handles {
                    handle.abort();
                }
            }
        }
        impl<T> Default for JoinSet<T> {
            fn default() -> Self {
                Self { handles: Vec::new() }
            }
        }
    }

    pub mod runtime {
        use super::SendFut;
        use std::future::Future;

        pub struct Runtime(std::sync::Arc<::tokio::runtime::Runtime>);
        impl Runtime {
            pub fn new() -> std::io::Result<Self> {
                Ok(Self::wrap(::tokio::runtime::Builder::new_current_thread().build()?))
            }
            pub(crate) fn wrap(rt: ::tokio::runtime::Runtime) -> Self {
                let rt = std::sync::Arc::new(rt);
                let _ = super::GLOBAL.set(rt.handle().clone());
                Self(rt)
            }
            /// Drive this current-thread runtime from the browser's
            /// event loop: nobody else polls it (block_on across a JS
            /// await parks on a condvar, which panics here), so tick
            /// it with bounded yield loops between setTimeouts.
            /// Spawned tasks awaiting fetch wake into its queue and
            /// run on the next tick.
            pub fn drive(&self) {
                let rt = self.0.clone();
                wasm_bindgen_futures::spawn_local(async move {
                    loop {
                        rt.block_on(async {
                            for _ in 0..256 {
                                ::tokio::task::yield_now().await;
                            }
                        });
                        crate::webtime::sleep(std::time::Duration::from_millis(8)).await;
                    }
                });
            }
            pub fn spawn<F>(&self, fut: F) -> ::tokio::task::JoinHandle<F::Output>
            where
                F: Future + 'static,
                F::Output: Send + 'static,
            {
                self.0.spawn(SendFut(fut))
            }
            pub fn spawn_blocking<F, T>(&self, f: F) -> ::tokio::task::JoinHandle<T>
            where
                F: FnOnce() -> T + 'static,
                T: Send + 'static,
            {
                self.0.spawn(SendFut(async move { f() }))
            }
            pub fn block_on<F: Future>(&self, fut: F) -> F::Output {
                self.0.block_on(fut)
            }
            pub fn handle(&self) -> Handle {
                Handle(self.0.handle().clone())
            }
            pub fn enter(&self) -> ::tokio::runtime::EnterGuard<'_> {
                self.0.enter()
            }
        }

        pub struct Handle(::tokio::runtime::Handle);
        impl Handle {
            pub fn try_current() -> Result<Self, ::tokio::runtime::TryCurrentError> {
                ::tokio::runtime::Handle::try_current().map(Self)
            }
            pub fn current() -> Self {
                Self(::tokio::runtime::Handle::current())
            }
            pub fn spawn<F>(&self, fut: F) -> ::tokio::task::JoinHandle<F::Output>
            where
                F: Future + 'static,
                F::Output: Send + 'static,
            {
                self.0.spawn(SendFut(fut))
            }
            pub fn block_on<F: Future>(&self, fut: F) -> F::Output {
                self.0.block_on(fut)
            }
        }

        pub struct Builder(::tokio::runtime::Builder);
        impl Builder {
            pub fn new_current_thread() -> Self {
                Self(::tokio::runtime::Builder::new_current_thread())
            }
            pub fn new_multi_thread() -> Self {
                // No multi-thread runtime on wasm32.
                Self(::tokio::runtime::Builder::new_current_thread())
            }
            pub fn enable_time(&mut self) -> &mut Self {
                self // web: time is the shim above, not tokio's driver
            }
            pub fn enable_io(&mut self) -> &mut Self {
                self
            }
            pub fn enable_all(&mut self) -> &mut Self {
                self
            }
            pub fn start_paused(&mut self, _paused: bool) -> &mut Self {
                self // tokio test-util is not enabled on wasm
            }
            pub fn worker_threads(&mut self, _n: usize) -> &mut Self {
                self
            }
            pub fn thread_name(&mut self, _name: impl Into<String>) -> &mut Self {
                self
            }
            pub fn build(&mut self) -> std::io::Result<Runtime> {
                Ok(Runtime::wrap(self.0.build()?))
            }
        }
    }
}

/// reqwest::Response::chunk() has no wasm equivalent (bytes_stream
/// consumes the response); this wraps a response so upstream's
/// `resp.chunk().await` loops work unchanged, keeping the status,
/// URL, headers and content length it already read.
pub struct Chunked {
    status: reqwest::StatusCode,
    url: reqwest::Url,
    headers: reqwest::header::HeaderMap,
    content_length: Option<u64>,
    stream: std::pin::Pin<Box<dyn futures_util::Stream<Item = reqwest::Result<bytes::Bytes>>>>,
}
impl Chunked {
    pub fn new(resp: reqwest::Response) -> Self {
        let status = resp.status();
        let url = resp.url().clone();
        let headers = resp.headers().clone();
        let content_length = resp.content_length();
        Self { status, url, headers, content_length, stream: Box::pin(resp.bytes_stream()) }
    }
    pub fn status(&self) -> reqwest::StatusCode {
        self.status
    }
    pub fn url(&self) -> &reqwest::Url {
        &self.url
    }
    pub fn headers(&self) -> &reqwest::header::HeaderMap {
        &self.headers
    }
    pub fn content_length(&self) -> Option<u64> {
        self.content_length
    }
    pub async fn chunk(&mut self) -> reqwest::Result<Option<bytes::Bytes>> {
        use futures_util::StreamExt;
        match self.stream.next().await {
            Some(Ok(b)) => Ok(Some(b)),
            Some(Err(e)) => Err(e),
            None => Ok(None),
        }
    }
}

/// global-hotkey: system-wide shortcuts. Combinations parse and
/// serialize as upstream (the settings UI uses that); registering
/// them is inert in the browser, where only in-window shortcuts work.
pub mod global_hotkey {
    pub mod hotkey {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum Code {
            KeyA,
            KeyB,
            KeyC,
            KeyD,
            KeyE,
            KeyF,
            KeyG,
            KeyH,
            KeyI,
            KeyJ,
            KeyK,
            KeyL,
            KeyM,
            KeyN,
            KeyO,
            KeyP,
            KeyQ,
            KeyR,
            KeyS,
            KeyT,
            KeyU,
            KeyV,
            KeyW,
            KeyX,
            KeyY,
            KeyZ,
            Digit0,
            Digit1,
            Digit2,
            Digit3,
            Digit4,
            Digit5,
            Digit6,
            Digit7,
            Digit8,
            Digit9,
            F1,
            F2,
            F3,
            F4,
            F5,
            F6,
            F7,
            F8,
            F9,
            F10,
            F11,
            F12,
            F13,
            F14,
            F15,
            F16,
            F17,
            F18,
            F19,
            F20,
            F21,
            F22,
            F23,
            F24,
            ArrowUp,
            ArrowDown,
            ArrowLeft,
            ArrowRight,
            Space,
            Enter,
            Tab,
            Backspace,
            Delete,
            Insert,
            Home,
            End,
            PageUp,
            PageDown,
            Minus,
            Equal,
            Comma,
            Period,
            Semicolon,
            Slash,
            Backslash,
            BracketLeft,
            BracketRight,
            Backquote,
            Quote,
            IntlBackslash,
            CapsLock,
            Escape,
        }
        impl std::str::FromStr for Code {
            type Err = String;
            fn from_str(s: &str) -> Result<Self, String> {
                Ok(match s {
                "KeyA" => Code::KeyA,
                "KeyB" => Code::KeyB,
                "KeyC" => Code::KeyC,
                "KeyD" => Code::KeyD,
                "KeyE" => Code::KeyE,
                "KeyF" => Code::KeyF,
                "KeyG" => Code::KeyG,
                "KeyH" => Code::KeyH,
                "KeyI" => Code::KeyI,
                "KeyJ" => Code::KeyJ,
                "KeyK" => Code::KeyK,
                "KeyL" => Code::KeyL,
                "KeyM" => Code::KeyM,
                "KeyN" => Code::KeyN,
                "KeyO" => Code::KeyO,
                "KeyP" => Code::KeyP,
                "KeyQ" => Code::KeyQ,
                "KeyR" => Code::KeyR,
                "KeyS" => Code::KeyS,
                "KeyT" => Code::KeyT,
                "KeyU" => Code::KeyU,
                "KeyV" => Code::KeyV,
                "KeyW" => Code::KeyW,
                "KeyX" => Code::KeyX,
                "KeyY" => Code::KeyY,
                "KeyZ" => Code::KeyZ,
                "Digit0" => Code::Digit0,
                "Digit1" => Code::Digit1,
                "Digit2" => Code::Digit2,
                "Digit3" => Code::Digit3,
                "Digit4" => Code::Digit4,
                "Digit5" => Code::Digit5,
                "Digit6" => Code::Digit6,
                "Digit7" => Code::Digit7,
                "Digit8" => Code::Digit8,
                "Digit9" => Code::Digit9,
                "F1" => Code::F1,
                "F2" => Code::F2,
                "F3" => Code::F3,
                "F4" => Code::F4,
                "F5" => Code::F5,
                "F6" => Code::F6,
                "F7" => Code::F7,
                "F8" => Code::F8,
                "F9" => Code::F9,
                "F10" => Code::F10,
                "F11" => Code::F11,
                "F12" => Code::F12,
                "F13" => Code::F13,
                "F14" => Code::F14,
                "F15" => Code::F15,
                "F16" => Code::F16,
                "F17" => Code::F17,
                "F18" => Code::F18,
                "F19" => Code::F19,
                "F20" => Code::F20,
                "F21" => Code::F21,
                "F22" => Code::F22,
                "F23" => Code::F23,
                "F24" => Code::F24,
                "ArrowUp" => Code::ArrowUp,
                "ArrowDown" => Code::ArrowDown,
                "ArrowLeft" => Code::ArrowLeft,
                "ArrowRight" => Code::ArrowRight,
                "Space" => Code::Space,
                "Enter" => Code::Enter,
                "Tab" => Code::Tab,
                "Backspace" => Code::Backspace,
                "Delete" => Code::Delete,
                "Insert" => Code::Insert,
                "Home" => Code::Home,
                "End" => Code::End,
                "PageUp" => Code::PageUp,
                "PageDown" => Code::PageDown,
                "Minus" => Code::Minus,
                "Equal" => Code::Equal,
                "Comma" => Code::Comma,
                "Period" => Code::Period,
                "Semicolon" => Code::Semicolon,
                "Slash" => Code::Slash,
                "Backslash" => Code::Backslash,
                "BracketLeft" => Code::BracketLeft,
                "BracketRight" => Code::BracketRight,
                "Backquote" => Code::Backquote,
                "Quote" => Code::Quote,
                "IntlBackslash" => Code::IntlBackslash,
                "CapsLock" => Code::CapsLock,
                "Escape" => Code::Escape,
                    _ => return Err(format!("unknown key {s}")),
                })
            }
        }
        impl std::fmt::Display for Code {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(match self {
                Code::KeyA => "KeyA",
                Code::KeyB => "KeyB",
                Code::KeyC => "KeyC",
                Code::KeyD => "KeyD",
                Code::KeyE => "KeyE",
                Code::KeyF => "KeyF",
                Code::KeyG => "KeyG",
                Code::KeyH => "KeyH",
                Code::KeyI => "KeyI",
                Code::KeyJ => "KeyJ",
                Code::KeyK => "KeyK",
                Code::KeyL => "KeyL",
                Code::KeyM => "KeyM",
                Code::KeyN => "KeyN",
                Code::KeyO => "KeyO",
                Code::KeyP => "KeyP",
                Code::KeyQ => "KeyQ",
                Code::KeyR => "KeyR",
                Code::KeyS => "KeyS",
                Code::KeyT => "KeyT",
                Code::KeyU => "KeyU",
                Code::KeyV => "KeyV",
                Code::KeyW => "KeyW",
                Code::KeyX => "KeyX",
                Code::KeyY => "KeyY",
                Code::KeyZ => "KeyZ",
                Code::Digit0 => "Digit0",
                Code::Digit1 => "Digit1",
                Code::Digit2 => "Digit2",
                Code::Digit3 => "Digit3",
                Code::Digit4 => "Digit4",
                Code::Digit5 => "Digit5",
                Code::Digit6 => "Digit6",
                Code::Digit7 => "Digit7",
                Code::Digit8 => "Digit8",
                Code::Digit9 => "Digit9",
                Code::F1 => "F1",
                Code::F2 => "F2",
                Code::F3 => "F3",
                Code::F4 => "F4",
                Code::F5 => "F5",
                Code::F6 => "F6",
                Code::F7 => "F7",
                Code::F8 => "F8",
                Code::F9 => "F9",
                Code::F10 => "F10",
                Code::F11 => "F11",
                Code::F12 => "F12",
                Code::F13 => "F13",
                Code::F14 => "F14",
                Code::F15 => "F15",
                Code::F16 => "F16",
                Code::F17 => "F17",
                Code::F18 => "F18",
                Code::F19 => "F19",
                Code::F20 => "F20",
                Code::F21 => "F21",
                Code::F22 => "F22",
                Code::F23 => "F23",
                Code::F24 => "F24",
                Code::ArrowUp => "ArrowUp",
                Code::ArrowDown => "ArrowDown",
                Code::ArrowLeft => "ArrowLeft",
                Code::ArrowRight => "ArrowRight",
                Code::Space => "Space",
                Code::Enter => "Enter",
                Code::Tab => "Tab",
                Code::Backspace => "Backspace",
                Code::Delete => "Delete",
                Code::Insert => "Insert",
                Code::Home => "Home",
                Code::End => "End",
                Code::PageUp => "PageUp",
                Code::PageDown => "PageDown",
                Code::Minus => "Minus",
                Code::Equal => "Equal",
                Code::Comma => "Comma",
                Code::Period => "Period",
                Code::Semicolon => "Semicolon",
                Code::Slash => "Slash",
                Code::Backslash => "Backslash",
                Code::BracketLeft => "BracketLeft",
                Code::BracketRight => "BracketRight",
                Code::Backquote => "Backquote",
                Code::Quote => "Quote",
                Code::IntlBackslash => "IntlBackslash",
                Code::CapsLock => "CapsLock",
                Code::Escape => "Escape",
                })
            }
        }
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
        pub struct Modifiers(u8);
        impl Modifiers {
            pub const SHIFT: Self = Self(1);
            pub const CONTROL: Self = Self(2);
            pub const ALT: Self = Self(4);
            pub const META: Self = Self(8);
            pub fn empty() -> Self { Self(0) }
            pub fn contains(&self, other: Self) -> bool { self.0 & other.0 == other.0 }
            pub fn intersects(&self, other: Self) -> bool { self.0 & other.0 != 0 }
            pub fn set(&mut self, other: Self, on: bool) {
                if on { self.0 |= other.0; } else { self.0 &= !other.0; }
            }
            pub fn is_empty(&self) -> bool { self.0 == 0 }
        }
        impl std::ops::BitOr for Modifiers {
            type Output = Self;
            fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
        }

        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub struct HotKey {
            pub mods: Modifiers,
            pub key: Code,
        }
        impl HotKey {
            pub fn new(mods: Option<Modifiers>, key: Code) -> Self {
                Self { mods: mods.unwrap_or_default(), key }
            }
            pub fn id(&self) -> u32 {
                ((self.mods.0 as u32) << 16) | (self.key as u32)
            }
            pub fn matches(&self, mods: Modifiers, key: Code) -> bool {
                self.mods == mods && self.key == key
            }
            pub fn into_string(self) -> String {
                let mut parts: Vec<&str> = Vec::new();
                if self.mods.contains(Modifiers::CONTROL) { parts.push("control"); }
                if self.mods.contains(Modifiers::ALT) { parts.push("alt"); }
                if self.mods.contains(Modifiers::SHIFT) { parts.push("shift"); }
                if self.mods.contains(Modifiers::META) { parts.push("meta"); }
                let mut out = parts.join("+");
                if !out.is_empty() { out.push('+'); }
                out.push_str(&self.key.to_string());
                out
            }
        }
        impl std::str::FromStr for HotKey {
            type Err = String;
            fn from_str(s: &str) -> Result<Self, String> {
                let mut mods = Modifiers::empty();
                let mut key = None;
                for part in s.split('+') {
                    match part.to_ascii_lowercase().as_str() {
                        "control" | "ctrl" => mods.set(Modifiers::CONTROL, true),
                        "alt" | "option" => mods.set(Modifiers::ALT, true),
                        "shift" => mods.set(Modifiers::SHIFT, true),
                        "meta" | "cmd" | "command" | "super" | "win" => mods.set(Modifiers::META, true),
                        _ => {
                            if key.is_some() {
                                return Err(format!("bad combination {s}"));
                            }
                            key = Some(part.parse::<Code>()?);
                        }
                    }
                }
                Ok(Self { mods, key: key.ok_or_else(|| format!("bad combination {s}"))? })
            }
        }
        impl std::fmt::Display for HotKey {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(&self.into_string())
            }
        }
    }

    #[derive(Debug)]
    pub struct Error;
    impl std::fmt::Display for Error {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("global hotkeys are not available in the browser")
        }
    }
    impl std::error::Error for Error {}

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum HotKeyState {
        Pressed,
        Released,
    }
    #[derive(Clone, Copy, Debug)]
    pub struct GlobalHotKeyEvent {
        pub id: u32,
        pub state: HotKeyState,
    }
    impl GlobalHotKeyEvent {
        pub fn set_event_handler<F>(_handler: Option<F>)
        where
            F: Fn(GlobalHotKeyEvent) + Send + Sync + 'static,
        {
        }
    }

    pub struct GlobalHotKeyManager;
    impl GlobalHotKeyManager {
        pub fn new() -> Result<Self, Error> { Ok(Self) }
        pub fn register(&self, _hotkey: hotkey::HotKey) -> Result<(), Error> { Ok(()) }
        pub fn unregister(&self, _hotkey: hotkey::HotKey) -> Result<(), Error> { Ok(()) }
    }
}

/// souvlaki: OS media controls (SMTC/MPRIS/Now Playing). The browser
/// shell has none; attaching fails and upstream carries on without.
pub mod souvlaki {
    use std::time::Duration;

    #[derive(Debug)]
    pub struct Error;
    impl std::fmt::Display for Error {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("media controls are not available in the browser")
        }
    }
    impl std::error::Error for Error {}
    pub type Result<T> = std::result::Result<T, Error>;

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum LoopStatus {
        None,
        Track,
        Playlist,
    }
    impl LoopStatus {
        pub fn as_str(&self) -> &'static str {
            match self {
                LoopStatus::None => "None",
                LoopStatus::Track => "Track",
                LoopStatus::Playlist => "Playlist",
            }
        }
        pub fn from_name(name: &str) -> Option<Self> {
            match name {
                "None" => Some(Self::None),
                "Track" => Some(Self::Track),
                "Playlist" => Some(Self::Playlist),
                _ => None,
            }
        }
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum SeekDirection {
        Forward,
        Backward,
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct MediaPosition(pub Duration);

    #[derive(Clone, Debug, PartialEq)]
    pub enum MediaControlEvent {
        Play,
        Pause,
        Toggle,
        Next,
        Previous,
        Stop,
        Raise,
        Quit,
        Seek(SeekDirection),
        SeekBy(SeekDirection, Duration),
        SetPosition(MediaPosition),
        SetVolume(f64),
        SetShuffle(bool),
        SetLoopStatus(LoopStatus),
    }

    pub struct PlatformConfig<'a> {
        pub display_name: &'a str,
        pub dbus_name: &'a str,
        pub desktop_entry: Option<&'a str>,
        pub hwnd: Option<*mut std::ffi::c_void>,
    }

    pub struct MediaMetadata<'a> {
        pub title: Option<&'a str>,
        pub artist: Option<&'a str>,
        pub album: Option<&'a str>,
        pub cover_url: Option<&'a str>,
        pub duration: Option<Duration>,
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum MediaPlayback {
        Playing { progress: Option<MediaPosition> },
        Paused { progress: Option<MediaPosition> },
        Stopped,
    }

    pub struct MediaControls;
    impl MediaControls {
        pub fn new(_config: PlatformConfig<'_>) -> Result<Self> {
            Err(Error)
        }
        pub fn attach<F>(&mut self, _handler: F) -> Result<()>
        where
            F: Fn(MediaControlEvent) + Send + 'static,
        {
            Err(Error)
        }
        pub fn detach(&mut self) -> Result<()> {
            Ok(())
        }
        pub fn set_metadata(&mut self, _metadata: MediaMetadata<'_>) -> Result<()> {
            Ok(())
        }
        pub fn set_playback(&mut self, _playback: MediaPlayback) -> Result<()> {
            Ok(())
        }
        pub fn seeked(&mut self, _pos: Duration) -> Result<()> {
            Ok(())
        }
        pub fn set_volume(&mut self, _volume: f64) -> Result<()> {
            Ok(())
        }
        pub fn set_shuffle(&mut self, _shuffle: bool) -> Result<()> {
            Ok(())
        }
        pub fn set_loop_status(&mut self, _status: LoopStatus) -> Result<()> {
            Ok(())
        }
    }
}

/// tray-icon: the system tray. Building an icon fails in the browser;
/// upstream then runs without one.
pub mod tray_icon {
    #[derive(Debug)]
    pub struct Error;
    impl std::fmt::Display for Error {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("the system tray is not available in the browser")
        }
    }
    impl std::error::Error for Error {}
    pub type Result<T> = std::result::Result<T, Error>;

    pub struct Icon;
    impl Icon {
        pub fn from_rgba(_rgba: Vec<u8>, _width: u32, _height: u32) -> Result<Self> {
            Ok(Self)
        }
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum MouseButton {
        Left,
        Right,
        Middle,
    }
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum MouseButtonState {
        Up,
        Down,
    }
    #[derive(Clone, Debug)]
    pub enum TrayIconEvent {
        Click { button: MouseButton, button_state: MouseButtonState },
        DoubleClick { button: MouseButton },
        Enter,
        Leave,
        Move,
    }
    impl TrayIconEvent {
        pub fn set_event_handler<F>(_handler: Option<F>)
        where
            F: Fn(TrayIconEvent) + Send + Sync + 'static,
        {
        }
    }

    pub struct TrayIcon;
    impl TrayIcon {
        pub fn set_tooltip(&self, _tooltip: Option<String>) -> Result<()> {
            Ok(())
        }
    }

    #[derive(Default)]
    pub struct TrayIconBuilder;
    impl TrayIconBuilder {
        pub fn new() -> Self {
            Self
        }
        pub fn with_icon(self, _icon: Icon) -> Self {
            self
        }
        pub fn with_tooltip(self, _tooltip: impl Into<String>) -> Self {
            self
        }
        pub fn with_menu(self, _menu: Box<menu::Menu>) -> Self {
            self
        }
        pub fn with_menu_on_left_click(self, _on: bool) -> Self {
            self
        }
        pub fn build(self) -> Result<TrayIcon> {
            Err(Error)
        }
    }

    pub mod menu {
        use super::{Error, Result};

        pub trait IsMenuItem {}
        pub struct Accelerator;

        #[derive(Clone, Debug, PartialEq, Eq, Hash)]
        pub struct MenuId(pub String);
        impl AsRef<str> for MenuId {
            fn as_ref(&self) -> &str {
                &self.0
            }
        }

        pub struct MenuItem;
        impl IsMenuItem for MenuItem {}
        impl MenuItem {
            pub fn with_id(_id: impl Into<String>, _text: impl Into<String>, _enabled: bool, _accelerator: Option<Accelerator>) -> Self {
                Self
            }
            pub fn set_text(&self, _text: impl Into<String>) {}
            pub fn set_enabled(&self, _enabled: bool) {}
        }

        pub struct PredefinedMenuItem;
        impl IsMenuItem for PredefinedMenuItem {}
        impl PredefinedMenuItem {
            pub fn separator() -> Self {
                Self
            }
        }

        pub struct Menu;
        impl Menu {
            pub fn with_items(_items: &[&dyn IsMenuItem]) -> Result<Self> {
                Ok(Self)
            }
        }

        pub struct MenuEvent {
            pub id: MenuId,
        }
        impl MenuEvent {
            pub fn set_event_handler<F>(_handler: Option<F>)
            where
                F: Fn(MenuEvent) + Send + Sync + 'static,
            {
            }
        }
        pub use super::Error as _MenuError;
        #[allow(dead_code)]
        fn _unused(_: Error) {}
    }
}

/// rusqlite: the listening-history SQLite database. Opening it fails
/// in the browser and upstream runs without history; the API surface
/// is kept so history.rs compiles verbatim.
pub mod rusqlite {
    use std::path::Path;
    use std::time::Duration;

    #[derive(Debug)]
    pub struct Error;
    impl std::fmt::Display for Error {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("SQLite is not available in the browser")
        }
    }
    impl std::error::Error for Error {}
    pub type Result<T> = std::result::Result<T, Error>;

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum ErrorCode {
        DatabaseCorrupt,
        NotADatabase,
    }
    impl Error {
        pub fn sqlite_error_code(&self) -> Option<ErrorCode> {
            None
        }
    }

    pub trait Params {}
    impl Params for () {}
    impl Params for [u8; 0] {}
    impl<T> Params for [T; 1] {}
    impl<T> Params for [T; 2] {}
    impl<T> Params for [T; 3] {}
    impl<T> Params for [T; 4] {}
    impl<A> Params for (A,) {}
    impl<A, B> Params for (A, B) {}
    impl<A, B, C> Params for (A, B, C) {}
    impl<A, B, C, D> Params for (A, B, C, D) {}
    impl<A, B, C, D, E> Params for (A, B, C, D, E) {}
    impl<A, B, C, D, E, F> Params for (A, B, C, D, E, F) {}
    impl<A, B, C, D, E, F, G> Params for (A, B, C, D, E, F, G) {}

    #[macro_export]
    macro_rules! __rusqlite_params {
        ($($p:expr),* $(,)?) => {
            ($(&$p,)*)
        };
    }
    pub use __rusqlite_params as params;

    pub trait OptionalExtension<T> {
        fn optional(self) -> Result<Option<T>>;
    }
    impl<T> OptionalExtension<T> for Result<T> {
        fn optional(self) -> Result<Option<T>> {
            self.map(Some)
        }
    }

    pub struct Row;
    impl Row {
        pub fn get<I, T>(&self, _idx: I) -> Result<T> {
            Err(Error)
        }
    }

    pub struct Rows<'a> {
        _marker: std::marker::PhantomData<&'a ()>,
    }
    impl Rows<'_> {
        pub fn next(&mut self) -> Result<Option<&Row>> {
            Ok(None)
        }
    }

    pub struct Statement<'a> {
        _marker: std::marker::PhantomData<&'a ()>,
    }
    impl Statement<'_> {
        pub fn execute<P: Params>(&mut self, _params: P) -> Result<usize> {
            Err(Error)
        }
        pub fn query<P: Params>(&mut self, _params: P) -> Result<Rows<'_>> {
            Err(Error)
        }
        pub fn query_map<T, P: Params, F>(&mut self, _params: P, _f: F) -> Result<std::vec::IntoIter<Result<T>>>
        where
            F: FnMut(&Row) -> Result<T>,
        {
            Err(Error)
        }
    }

    pub struct Connection;
    impl Connection {
        pub fn open<P: AsRef<Path>>(_path: P) -> Result<Self> {
            Err(Error)
        }
        pub fn busy_timeout(&self, _timeout: Duration) -> Result<()> {
            Err(Error)
        }
        pub fn execute<P: Params>(&self, _sql: &str, _params: P) -> Result<usize> {
            Err(Error)
        }
        pub fn execute_batch(&self, _sql: &str) -> Result<()> {
            Err(Error)
        }
        pub fn prepare(&self, _sql: &str) -> Result<Statement<'_>> {
            Err(Error)
        }
        pub fn query_row<P: Params, T, F>(&self, _sql: &str, _params: P, _f: F) -> Result<T>
        where
            F: FnOnce(&Row) -> Result<T>,
        {
            Err(Error)
        }
        pub fn pragma_update<V>(&self, _schema: Option<&str>, _name: &str, _value: V) -> Result<()> {
            Err(Error)
        }
        pub fn pragma_query_value<T, F>(&self, _schema: Option<&str>, _name: &str, _f: F) -> Result<T>
        where
            F: FnOnce(&Row) -> Result<T>,
        {
            Err(Error)
        }
        pub fn transaction(&mut self) -> Result<Transaction<'_>> {
            Err(Error)
        }
        pub fn last_insert_rowid(&self) -> i64 {
            0
        }
    }

    pub struct Transaction<'a> {
        conn: &'a Connection,
    }
    impl std::ops::Deref for Transaction<'_> {
        type Target = Connection;
        fn deref(&self) -> &Connection {
            self.conn
        }
    }
    impl Transaction<'_> {
        pub fn commit(self) -> Result<()> {
            Err(Error)
        }
    }
}

/// rquickjs: the embedded QuickJS that solves stream-URL challenges.
/// Creating a runtime fails in the browser (the shell resolves
/// streams through the resolver instead); upstream reports the solve
/// as failed and falls back.
pub mod rquickjs {
    #[derive(Debug)]
    pub enum Error {
        Exception,
        Unavailable,
    }
    impl std::fmt::Display for Error {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("QuickJS is not available in the browser")
        }
    }
    impl std::error::Error for Error {}
    pub type Result<T> = std::result::Result<T, Error>;

    pub struct Runtime;
    impl Runtime {
        pub fn new() -> Result<Self> {
            Err(Error::Unavailable)
        }
        pub fn set_max_stack_size(&self, _size: usize) {}
        pub fn set_interrupt_handler(&self, _handler: Option<Box<dyn FnMut() -> bool>>) {}
    }

    pub struct Context;
    impl Context {
        pub fn full(_runtime: &Runtime) -> Result<Self> {
            Err(Error::Unavailable)
        }
        pub fn with<F, T>(&self, f: F) -> T
        where
            F: FnOnce(Ctx) -> T,
        {
            f(Ctx)
        }
    }

    pub struct Exception;
    impl std::fmt::Display for Exception {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("exception")
        }
    }
    pub struct JsString;
    impl JsString {
        pub fn to_string(&self) -> Result<String> {
            Err(Error::Unavailable)
        }
    }
    pub struct Value;
    impl Value {
        pub fn as_exception(&self) -> Option<Exception> {
            None
        }
        pub fn as_string(&self) -> Option<JsString> {
            None
        }
    }

    pub struct RawCtx;
    impl RawCtx {
        pub fn as_ptr(&self) -> *mut qjs::JSContext {
            std::ptr::null_mut()
        }
    }

    #[derive(Clone, Copy)]
    pub struct Ctx;
    impl Ctx {
        pub fn eval<T>(&self, _src: String) -> Result<T> {
            Err(Error::Unavailable)
        }
        pub fn catch(&self) -> Value {
            Value
        }
        pub fn as_raw(&self) -> RawCtx {
            RawCtx
        }
    }

    pub mod qjs {
        pub enum JSContext {}
        #[derive(Clone, Copy)]
        pub struct JSValue {
            _bits: u64,
        }
        pub const JS_EVAL_TYPE_GLOBAL: u32 = 0;
        pub const JS_EVAL_FLAG_COMPILE_ONLY: u32 = 1 << 5;
        pub const JS_WRITE_OBJ_BYTECODE: u32 = 1 << 0;
        pub const JS_WRITE_OBJ_STRIP_SOURCE: u32 = 1 << 4;
        pub const JS_WRITE_OBJ_STRIP_DEBUG: u32 = 1 << 5;
        pub const JS_READ_OBJ_BYTECODE: u32 = 1 << 0;

        /// # Safety
        /// Never callable in the browser: no runtime exists to give a
        /// context, and upstream only reaches here with one.
        pub unsafe fn JS_Eval(
            _ctx: *mut JSContext,
            _input: *const u8,
            _input_len: usize,
            _filename: *const std::ffi::c_char,
            _flags: i32,
        ) -> JSValue {
            JSValue { _bits: 0 }
        }
        /// # Safety
        /// See `JS_Eval`.
        pub unsafe fn JS_IsException(_value: JSValue) -> bool {
            true
        }
        /// # Safety
        /// See `JS_Eval`.
        pub unsafe fn JS_WriteObject(
            _ctx: *mut JSContext,
            _len: *mut usize,
            _value: JSValue,
            _flags: i32,
        ) -> *mut u8 {
            std::ptr::null_mut()
        }
        /// # Safety
        /// See `JS_Eval`.
        pub unsafe fn JS_FreeValue(_ctx: *mut JSContext, _value: JSValue) {}
        /// # Safety
        /// See `JS_Eval`.
        pub unsafe fn js_free(_ctx: *mut JSContext, _ptr: *mut std::ffi::c_void) {}
        /// # Safety
        /// See `JS_Eval`.
        pub unsafe fn JS_ReadObject(
            _ctx: *mut JSContext,
            _buf: *const u8,
            _len: usize,
            _flags: i32,
        ) -> JSValue {
            JSValue { _bits: 0 }
        }
        /// # Safety
        /// See `JS_Eval`.
        pub unsafe fn JS_EvalFunction(_ctx: *mut JSContext, _value: JSValue) -> JSValue {
            JSValue { _bits: 0 }
        }
    }
}

/// openh264: CPU H.264 decoding for music videos and animated
/// covers. Creating a decoder fails in the browser; upstream then
/// shows no video, as it does for a stream it can't decode.
pub mod openh264 {
    #[derive(Debug)]
    pub struct Error;
    impl std::fmt::Display for Error {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("H.264 decoding is not available in the browser")
        }
    }
    impl std::error::Error for Error {}
    pub type Result<T> = std::result::Result<T, Error>;

    pub struct OpenH264API;
    impl OpenH264API {
        pub fn from_source() -> Self {
            Self
        }
    }

    /// Split an Annex B stream at its start codes, as upstream's does.
    pub fn nal_units(data: &[u8]) -> impl Iterator<Item = &[u8]> {
        let mut starts = Vec::new();
        let mut i = 0;
        while i + 3 <= data.len() {
            if data[i..].starts_with(&[0, 0, 1]) {
                starts.push(i);
                i += 3;
            } else if i + 4 <= data.len() && data[i..].starts_with(&[0, 0, 0, 1]) {
                starts.push(i);
                i += 4;
            } else {
                i += 1;
            }
        }
        starts.push(data.len());
        starts.windows(2).map(move |w| &data[w[0]..w[1]]).collect::<Vec<_>>().into_iter()
    }

    pub mod formats {
        pub trait YUVSource {
            fn dimensions(&self) -> (usize, usize);
            fn strides(&self) -> (usize, usize, usize);
            fn y(&self) -> &[u8];
            fn u(&self) -> &[u8];
            fn v(&self) -> &[u8];
        }
        pub struct RgbSliceU8<'a> {
            _rgb: &'a [u8],
            _size: (usize, usize),
        }
        impl<'a> RgbSliceU8<'a> {
            pub fn new(rgb: &'a [u8], size: (usize, usize)) -> Self {
                Self { _rgb: rgb, _size: size }
            }
        }
        pub struct YUVBuffer;
        impl YUVBuffer {
            pub fn from_rgb_source(_source: RgbSliceU8<'_>) -> Self {
                Self
            }
        }
        impl YUVSource for YUVBuffer {
            fn dimensions(&self) -> (usize, usize) {
                (0, 0)
            }
            fn strides(&self) -> (usize, usize, usize) {
                (0, 0, 0)
            }
            fn y(&self) -> &[u8] {
                &[]
            }
            fn u(&self) -> &[u8] {
                &[]
            }
            fn v(&self) -> &[u8] {
                &[]
            }
        }
    }

    pub mod decoder {
        use super::formats::YUVSource;
        use super::{Error, OpenH264API, Result};

        #[derive(Clone, Copy)]
        pub enum Flush {
            Flush,
            NoFlush,
        }
        #[derive(Default)]
        pub struct DecoderConfig;
        impl DecoderConfig {
            pub fn new() -> Self {
                Self
            }
            pub fn flush_after_decode(self, _flush: Flush) -> Self {
                self
            }
        }

        pub struct DecodedYUV;
        impl YUVSource for DecodedYUV {
            fn dimensions(&self) -> (usize, usize) {
                (0, 0)
            }
            fn strides(&self) -> (usize, usize, usize) {
                (0, 0, 0)
            }
            fn y(&self) -> &[u8] {
                &[]
            }
            fn u(&self) -> &[u8] {
                &[]
            }
            fn v(&self) -> &[u8] {
                &[]
            }
        }

        pub struct Decoder;
        impl Decoder {
            pub fn new() -> Result<Self> {
                Err(Error)
            }
            pub fn with_api_config(_api: OpenH264API, _config: DecoderConfig) -> Result<Self> {
                Err(Error)
            }
            pub fn decode(&mut self, _data: &[u8]) -> Result<Option<DecodedYUV>> {
                Err(Error)
            }
            pub fn flush_remaining(&mut self) -> Result<Vec<DecodedYUV>> {
                Err(Error)
            }
        }
    }

    pub mod encoder {
        use super::{Error, OpenH264API, Result};
        #[derive(Default)]
        pub struct EncoderConfig;
        impl EncoderConfig {
            pub fn new() -> Self {
                Self
            }
        }
        pub struct Encoder;
        impl Encoder {
            pub fn with_api_config(_api: OpenH264API, _config: EncoderConfig) -> Result<Self> {
                Err(Error)
            }
        }
    }
}

/// ort: ONNX Runtime, loaded by the Sing worker child process. It
/// cannot load in the browser; the worker never starts here.
pub mod ort {
    use std::path::Path;

    #[derive(Debug)]
    pub struct Error<T = ()> {
        _marker: std::marker::PhantomData<T>,
    }
    impl<T> std::fmt::Display for Error<T> {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("ONNX Runtime is not available in the browser")
        }
    }
    impl<T: std::fmt::Debug> std::error::Error for Error<T> {}
    pub type Result<T> = std::result::Result<T, Error>;

    fn err<T>() -> Error<T> {
        Error { _marker: std::marker::PhantomData }
    }

    pub struct Environment;
    pub struct EnvBuilder;
    impl EnvBuilder {
        pub fn with_name(self, _name: &str) -> Self {
            self
        }
        pub fn build(self) -> Result<Environment> {
            Err(err())
        }
    }
    pub fn init_from<P: AsRef<Path>>(_path: P) -> Result<EnvBuilder> {
        Err(err())
    }

    pub mod util {
        use super::{err, Result};
        use std::path::Path;
        pub fn preload_dylib<P: AsRef<Path>>(_path: P) -> Result<()> {
            Err(err())
        }
    }

    pub mod ep {
        pub struct ExecutionProviderDispatch;
        pub struct DirectML;
        impl DirectML {
            pub fn build(self) -> ExecutionProviderDispatch {
                ExecutionProviderDispatch
            }
        }
        impl Default for DirectML {
            fn default() -> Self {
                Self
            }
        }
        pub struct CoreML;
        impl CoreML {
            pub fn build(self) -> ExecutionProviderDispatch {
                ExecutionProviderDispatch
            }
        }
        impl Default for CoreML {
            fn default() -> Self {
                Self
            }
        }
        impl ExecutionProviderDispatch {
            pub fn error_on_failure(self) -> Self {
                self
            }
        }
    }

    pub mod value {
        use super::{err, Result};
        pub struct Tensor;
        impl Tensor {
            pub fn from_array(_data: ([usize; 4], Vec<f32>)) -> Result<Self> {
                Err(err())
            }
        }
        pub struct Value;
        impl Value {
            pub fn try_extract_tensor<T>(&self) -> Result<(Vec<i64>, &[T])> {
                Err(err())
            }
        }
    }

    #[macro_export]
    macro_rules! __ort_inputs {
        ($($name:expr => $value:expr),* $(,)?) => {
            vec![$(($name, $value)),*]
        };
    }
    pub use __ort_inputs as inputs;

    pub mod session {
        use super::value::{Tensor, Value};
        use super::{err, Environment, Error, Result};
        use std::path::Path;

        pub struct Outlet {
            name: String,
        }
        impl Outlet {
            pub fn name(&self) -> &str {
                &self.name
            }
        }

        pub struct Outputs;
        impl std::ops::Index<&str> for Outputs {
            type Output = Value;
            fn index(&self, _name: &str) -> &Value {
                static VALUE: Value = Value;
                &VALUE
            }
        }

        pub struct Session;
        impl Session {
            pub fn builder(_env: &Environment) -> Result<builder::SessionBuilder> {
                Err(err())
            }
            pub fn inputs(&self) -> &[Outlet] {
                &[]
            }
            pub fn outputs(&self) -> &[Outlet] {
                &[]
            }
            pub fn run(&mut self, _inputs: Vec<(&str, Tensor)>) -> Result<Outputs> {
                Err(err())
            }
        }

        pub mod builder {
            use super::super::ep::ExecutionProviderDispatch;
            use super::super::{err, Error};
            use super::Session;
            use std::path::Path;

            #[derive(Clone, Copy)]
            pub enum GraphOptimizationLevel {
                Level1,
                Level2,
                Level3,
            }

            pub struct SessionBuilder;
            impl SessionBuilder {
                pub fn with_optimization_level(self, _level: GraphOptimizationLevel) -> Result<Self, Error<Self>> {
                    Err(err())
                }
                pub fn with_dimension_override(self, _name: &str, _value: i64) -> Result<Self, Error<Self>> {
                    Err(err())
                }
                pub fn with_memory_pattern(self, _on: bool) -> Result<Self, Error<Self>> {
                    Err(err())
                }
                pub fn with_parallel_execution(self, _on: bool) -> Result<Self, Error<Self>> {
                    Err(err())
                }
                pub fn with_execution_providers(self, _providers: [ExecutionProviderDispatch; 1]) -> Result<Self, Error<Self>> {
                    Err(err())
                }
                pub fn with_intra_threads(self, _threads: usize) -> Result<Self, Error<Self>> {
                    Err(err())
                }
                pub fn with_inter_threads(self, _threads: usize) -> Result<Self, Error<Self>> {
                    Err(err())
                }
                pub fn with_intra_op_spinning(self, _on: bool) -> Result<Self, Error<Self>> {
                    Err(err())
                }
                pub fn commit_from_file<P: AsRef<Path>>(self, _path: P) -> Result<Session, Error> {
                    Err(err())
                }
            }
        }
    }
}

/// tao: the sign-in/Turnstile child-process windows. Building a
/// window fails in the browser; upstream reports sign-in as failed
/// (the shell signs in with the OAuth device flow instead).
pub mod tao {
    #[derive(Debug)]
    pub struct Error;
    impl std::fmt::Display for Error {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("windows are not available in the browser")
        }
    }
    impl std::error::Error for Error {}
    pub type Result<T> = std::result::Result<T, Error>;

    pub mod dpi {
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct LogicalSize<T> {
            pub width: T,
            pub height: T,
        }
        impl<T> LogicalSize<T> {
            pub const fn new(width: T, height: T) -> Self {
                Self { width, height }
            }
        }
        impl LogicalSize<f64> {
            pub fn to_physical(&self, scale: f64) -> PhysicalSize<u32> {
                PhysicalSize::new((self.width * scale) as u32, (self.height * scale) as u32)
            }
        }
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub struct PhysicalSize<T> {
            pub width: T,
            pub height: T,
        }
        impl<T> PhysicalSize<T> {
            pub const fn new(width: T, height: T) -> Self {
                Self { width, height }
            }
        }
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub struct PhysicalPosition<T> {
            pub x: T,
            pub y: T,
        }
        impl<T> PhysicalPosition<T> {
            pub const fn new(x: T, y: T) -> Self {
                Self { x, y }
            }
        }
        impl PhysicalPosition<i32> {
            pub fn to_logical<U>(&self, scale: f64) -> LogicalPosition<f64> {
                LogicalPosition::new(self.x as f64 / scale, self.y as f64 / scale)
            }
        }
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct LogicalPosition<T> {
            pub x: T,
            pub y: T,
        }
        impl<T> LogicalPosition<T> {
            pub const fn new(x: T, y: T) -> Self {
                Self { x, y }
            }
        }
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub enum Position {
            Physical(PhysicalPosition<i32>),
            Logical(LogicalPosition<f64>),
        }
        impl From<PhysicalPosition<i32>> for Position {
            fn from(p: PhysicalPosition<i32>) -> Self {
                Position::Physical(p)
            }
        }
        impl From<LogicalPosition<f64>> for Position {
            fn from(p: LogicalPosition<f64>) -> Self {
                Position::Logical(p)
            }
        }
    }

    pub mod event {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum StartCause {
            Init,
            Poll,
            WaitCancelled { start: crate::webtime::Instant, requested_resume: Option<crate::webtime::Instant> },
            ResumeTimeReached { start: crate::webtime::Instant, requested_resume: crate::webtime::Instant },
        }
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum WindowEvent {
            CloseRequested,
            Destroyed,
            Focused(bool),
        }
        #[derive(Debug)]
        pub enum Event<T> {
            NewEvents(StartCause),
            WindowEvent { window_id: (), event: WindowEvent },
            UserEvent(T),
            MainEventsCleared,
            LoopDestroyed,
        }
    }

    pub mod event_loop {
        use super::event::Event;
        use crate::webtime::Instant;

        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum ControlFlow {
            Poll,
            Wait,
            WaitUntil(Instant),
            Exit,
        }

        pub struct EventLoopWindowTarget<T> {
            _marker: std::marker::PhantomData<T>,
        }

        pub struct EventLoopProxy<T> {
            _marker: std::marker::PhantomData<T>,
        }
        impl<T> Clone for EventLoopProxy<T> {
            fn clone(&self) -> Self {
                Self { _marker: std::marker::PhantomData }
            }
        }
        impl<T> EventLoopProxy<T> {
            pub fn send_event(&self, _event: T) -> Result<(), ()> {
                Err(())
            }
        }

        pub struct EventLoop<T> {
            _marker: std::marker::PhantomData<T>,
        }
        impl<T> EventLoop<T> {
            pub fn create_proxy(&self) -> EventLoopProxy<T> {
                EventLoopProxy { _marker: std::marker::PhantomData }
            }
            pub fn run_return<F>(&mut self, _handler: F)
            where
                F: FnMut(Event<T>, &EventLoopWindowTarget<T>, &mut ControlFlow),
            {
            }
        }

        pub struct EventLoopBuilder<T> {
            _marker: std::marker::PhantomData<T>,
        }
        impl<T> EventLoopBuilder<T> {
            pub fn with_user_event() -> Self {
                Self { _marker: std::marker::PhantomData }
            }
            pub fn build(&mut self) -> EventLoop<T> {
                EventLoop { _marker: std::marker::PhantomData }
            }
        }
    }

    pub mod platform {
        pub mod run_return {
            use super::super::event::Event;
            use super::super::event_loop::{ControlFlow, EventLoop, EventLoopWindowTarget};
            pub trait EventLoopExtRunReturn<T> {
                fn run_return<F>(&mut self, handler: F)
                where
                    F: FnMut(Event<T>, &EventLoopWindowTarget<T>, &mut ControlFlow);
            }
            impl<T> EventLoopExtRunReturn<T> for EventLoop<T> {
                fn run_return<F>(&mut self, _handler: F)
                where
                    F: FnMut(Event<T>, &EventLoopWindowTarget<T>, &mut ControlFlow),
                {
                }
            }
        }
    }

    pub mod window {
        use super::dpi::{LogicalSize, PhysicalPosition, PhysicalSize, Position};
        use super::event_loop::EventLoop;
        use super::{Error, Result};

        pub struct MonitorHandle;
        impl MonitorHandle {
            pub fn scale_factor(&self) -> f64 {
                1.0
            }
            pub fn position(&self) -> PhysicalPosition<i32> {
                PhysicalPosition::new(0, 0)
            }
            pub fn size(&self) -> PhysicalSize<u32> {
                PhysicalSize::new(0, 0)
            }
        }

        pub struct Window;
        impl Window {
            pub fn primary_monitor(&self) -> Option<MonitorHandle> {
                None
            }
            pub fn scale_factor(&self) -> f64 {
                1.0
            }
            pub fn outer_size(&self) -> PhysicalSize<u32> {
                PhysicalSize::new(0, 0)
            }
            pub fn inner_size(&self) -> PhysicalSize<u32> {
                PhysicalSize::new(0, 0)
            }
            pub fn set_outer_position(&self, _position: Position) {}
            pub fn is_visible(&self) -> bool {
                false
            }
            pub fn set_focusable(&self, _focusable: bool) {}
            pub fn set_visible(&self, _visible: bool) {}
            pub fn set_always_on_top(&self, _on: bool) {}
        }

        #[derive(Default)]
        pub struct WindowBuilder;
        impl WindowBuilder {
            pub fn new() -> Self {
                Self
            }
            pub fn with_title(self, _title: impl Into<String>) -> Self {
                self
            }
            pub fn with_inner_size(self, _size: LogicalSize<f64>) -> Self {
                self
            }
            pub fn with_visible(self, _visible: bool) -> Self {
                self
            }
            pub fn with_focused(self, _focused: bool) -> Self {
                self
            }
            pub fn build<T>(self, _event_loop: &EventLoop<T>) -> Result<Window> {
                Err(Error)
            }
        }
    }
}

/// wry: the system webview in the sign-in/Turnstile windows.
pub mod wry {
    use std::path::PathBuf;

    #[derive(Debug)]
    pub struct Error;
    impl std::fmt::Display for Error {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("the system webview is not available in the browser")
        }
    }
    impl std::error::Error for Error {}
    pub type Result<T> = std::result::Result<T, Error>;

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum PageLoadEvent {
        Started,
        Finished,
    }

    pub struct WebContext;
    impl WebContext {
        pub fn new(_data_directory: Option<PathBuf>) -> Self {
            Self
        }
    }

    pub mod cookie {
        pub struct Cookie<'a> {
            _marker: std::marker::PhantomData<&'a ()>,
        }
        impl Cookie<'_> {
            pub fn name(&self) -> &str {
                ""
            }
            pub fn value(&self) -> &str {
                ""
            }
            pub fn domain(&self) -> Option<&str> {
                None
            }
        }
    }

    pub struct Request<T> {
        body: T,
    }
    impl<T> Request<T> {
        pub fn body(&self) -> &T {
            &self.body
        }
    }

    pub struct ProxyEndpoint {
        pub host: String,
        pub port: String,
    }
    pub enum ProxyConfig {
        Http(ProxyEndpoint),
        Socks5(ProxyEndpoint),
    }

    pub struct WebView;
    impl WebView {
        pub fn cookies_for_url(&self, _url: &str) -> Result<Vec<cookie::Cookie<'static>>> {
            Err(Error)
        }
        pub fn cookies(&self) -> Result<Vec<cookie::Cookie<'static>>> {
            Err(Error)
        }
        pub fn evaluate_script(&self, _script: &str) -> Result<()> {
            Err(Error)
        }
    }

    pub struct WebViewBuilder<'a> {
        _marker: std::marker::PhantomData<&'a ()>,
    }
    impl<'a> WebViewBuilder<'a> {
        pub fn new() -> Self {
            Self { _marker: std::marker::PhantomData }
        }
        pub fn new_with_web_context(_context: &'a mut WebContext) -> Self {
            Self { _marker: std::marker::PhantomData }
        }
        pub fn with_url(self, _url: &str) -> Self {
            self
        }
        pub fn with_user_agent(self, _ua: &str) -> Self {
            self
        }
        pub fn with_initialization_script(self, _script: &str) -> Self {
            self
        }
        pub fn with_focused(self, _focused: bool) -> Self {
            self
        }
        pub fn with_on_page_load_handler<F>(self, _handler: F) -> Self
        where
            F: Fn(PageLoadEvent, String) + 'static,
        {
            self
        }
        pub fn with_ipc_handler<F>(self, _handler: F) -> Self
        where
            F: Fn(Request<String>) + 'static,
        {
            self
        }
        pub fn with_proxy_config(self, _config: ProxyConfig) -> Self {
            self
        }
        pub fn with_additional_browser_args(self, _args: impl Into<String>) -> Self {
            self
        }
        pub fn build(self, _window: &crate::web_shims::tao::window::Window) -> Result<WebView> {
            Err(Error)
        }
    }
}
