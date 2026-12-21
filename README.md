# YTM Web — port of ytm-rs/Aeri

WebAssembly port of [grapedjuice/ytm-rs](https://github.com/grapedjuice/ytm-rs)
(Aeri), licensed GPL-3.0 (see LICENSE). Mobile-only, Apple Music preset.

Upstream modules verbatim (small web adapters marked in code):
`model.rs`, `quality.rs`, `bidi.rs`, `innertube.rs`, `locale.rs`,
`theme.rs`, `preset.rs` (30 themes incl. Apple Music), `lyrics.rs`
(parsing; native fetch client cfg-gated), `ytm.rs` (home/search/library
parsing), plus extracted `backend.rs` types and `link.rs` page().
About 16.8k of upstream's 154k lines of Rust (src/) run here as-is.

Replaced for the browser: rodio -> HTMLAudioElement (stream via resolver
proxy, AAC), wry login -> OAuth device flow (token in localStorage only),
ytmapi transport -> resolver `/ytm/innertube`, storage -> localStorage.
Native-only upstream parts not ported: downloads, jam/listen-together,
Discord/Last.fm, equalizer DSP, uploads, desktop UI (src/ui).

Build: `cargo build --release --target wasm32-unknown-unknown`, then
`wasm-bindgen --target web --out-dir dist target/wasm32-unknown-unknown/release/ytm_web.wasm`,
serve `index.html` + dist output together.
