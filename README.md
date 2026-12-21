# YTM Web — port of ytm-rs/Aeri

WebAssembly port of [grapedjuice/ytm-rs](https://github.com/grapedjuice/ytm-rs)
(Aeri), licensed GPL-3.0 (see LICENSE). Mobile-only, Apple Music preset.
Served on GitHub Pages from this repo's root (`index.html` + the
base64-split `wasm.part.*` build output).

The Rust source of the port lives in this repo: `Cargo.toml`, `build.rs`,
and `src/` — the upstream module tree (UI, backend, sources, stream,
audio, lyrics, themes) with web adapters in place of native-only leaves
(webview login → OAuth device flow, rodio → HTMLAudioElement via the
resolver proxy, storage → localStorage, transport → resolver
`/ytm/innertube`). Adapter/stub files keep their upstream API and are
marked in code. `locales/` carries the upstream Fluent translations.

Build: `cargo build --release --target wasm32-unknown-unknown`, then
`wasm-bindgen --target web --out-dir dist target/wasm32-unknown-unknown/release/ytm_web.wasm`,
serve `index.html` + dist output together.
