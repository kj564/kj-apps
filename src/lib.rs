//! ytm-web: WASM port of ytm-rs/Aeri (grapedjuice/ytm-rs, GPL-3.0).
//! Upstream modules are ported verbatim where they compile for wasm32;
//! native-only leaf modules (webview login, tray, media keys, SQLite
//! history, ONNX Sing worker, H.264, QuickJS solver, keyring vault,
//! Discord IPC, global hotkeys, AirPlay/Chromecast discovery) keep
//! their upstream API as thin web adapters/stubs in the same files.
//! `auth` is the web OAuth device-flow adapter. Shell below: browser
//! audio/UI (unchanged).

// First: its tr! is used everywhere after (as upstream main.rs).
#[macro_use]
pub mod i18n;
pub mod auth;
pub mod webtime;
pub mod webthread;
pub mod web_shims;
pub use web_shims::{discord_rich_presence, liblzma, mdns_sd, native_tls, tokio_tungstenite};
pub mod airplay;
pub mod appicon;
pub mod art;
pub mod audio;
pub mod audio_cache;
pub mod autostart;
pub mod awake;
pub mod backdrop;
pub mod backend;
pub mod bidi;
pub mod cache;
pub mod canvas;
pub mod chromecast;
pub mod dash;
pub mod deeplink;
pub mod destination;
pub mod discord;
pub mod downloads;
pub mod elsewhere;
pub mod fullscreen;
pub mod heatmap;
pub mod history;
pub mod hls;
pub mod hook;
pub mod hotkeys;
pub mod images;
pub mod innertube;
pub mod jam;
pub mod jsc;
pub mod lastfm;
pub mod link;
pub mod listenbrainz;
pub mod locale;
pub mod login;
pub mod lookups;
pub mod lyrics;
pub mod lyrics_cache;
pub mod m4a;
pub mod media;
pub mod model;
pub mod mp3;
pub mod node;
pub mod notify;
pub mod occluded;
pub mod open;
pub mod opus;
pub mod playlist_export;
pub mod preset;
pub mod proxy;
pub mod quality;
pub mod recognize;
pub mod remote;
pub mod renderer;
pub mod rtss;
pub mod scrobble_store;
pub mod shader;
pub mod sing;
pub mod sources;
pub mod sponsorblock;
pub mod stream;
pub mod theme;
pub mod themes_site;
pub mod transfer;
pub mod translate;
pub mod tray;
pub mod trim;
pub mod turnstile;
pub mod ui;
pub mod update;
pub mod vault;
pub mod video;
pub mod webmusic;
pub mod ytdlp;
pub mod ytm;
pub mod ytmapi;
#[cfg(target_os = "macos")]
pub mod dock_icon;
#[cfg(target_os = "macos")]
pub mod macos;
#[cfg(test)]
pub mod scrobble_tests;

/// Window size on first launch, and the smallest it may be (points).
/// (Upstream main.rs constants.)
pub const DEFAULT_SIZE: [f32; 2] = [1200.0, 780.0];
pub const MIN_SIZE: [f32; 2] = [760.0, 480.0];

/// Milliseconds since 1970 (web adapter for upstream main.rs unix_ms,
/// which reads SystemTime; that panics on wasm32-unknown-unknown).
pub fn unix_ms() -> u64 {
    js_sys::Date::now() as u64
}

/// Seconds since 1970, by the system clock.
pub fn unix_secs() -> u64 {
    unix_ms() / 1000
}

/// The desktop session is Wayland (never in the browser).
pub fn wayland_session() -> bool {
    false
}

/// This run's window is a Wayland one (never in the browser).
pub fn wayland_window() -> bool {
    false
}

/// Where the app keeps its files. In the browser there is no data
/// directory; upstream modules join file names onto this and their
/// std::fs calls simply fail, which they already handle as a fresh
/// install. (Upstream main.rs data_dir uses ProjectDirs.)
/// `std::env::temp_dir()` panics on wasm32-unknown-unknown.
pub fn temp_dir() -> std::path::PathBuf {
    std::path::PathBuf::from("/tmp")
}

pub fn data_dir() -> std::path::PathBuf {
    std::path::PathBuf::from("/ytm-web")
}

use std::sync::{Arc, OnceLock};
use wasm_bindgen::prelude::*;

/// Entry point: upstream `main.rs`'s assembly, on eframe's WebRunner
/// instead of `run_native`. The native-only prelude (single-instance
/// deeplink pipe, webview child processes, updater, window-system
/// settling, heap trimming) has no browser form and is skipped; the
/// creation callback below is upstream's, with `hwnd` = None, the
/// shader background from whichever GPU context eframe web gives,
/// and no egui_extras file loaders beyond image decoding.
#[wasm_bindgen(start)]
pub async fn start() {
    console_error_panic_hook::set_once();
    // Upstream main() prelude, minus threads (spawn fails here; these
    // read files that don't exist and finish at once).
    proxy::init(&data_dir());
    drop(sources::load(&data_dir()));
    backend::sweep_own_parts(&data_dir());
    rtss::init(&data_dir());
    preset::load_installed(&preset::themes_dir(&data_dir()));
    ui::init_titlebar(&data_dir());

    let canvas = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.get_element_by_id("ytm-canvas"))
        .and_then(|e| e.dyn_into::<web_sys::HtmlCanvasElement>().ok())
        .expect("canvas #ytm-canvas");
    let _ = eframe::WebRunner::new()
        .start(
            canvas,
            eframe::WebOptions::default(),
            Box::new(|cc| {
                let language = cc.storage.and_then(|storage| storage.get_string("language")).filter(|l| !l.is_empty());
                // Set the locale before any background work can format its first message.
                i18n::init(language.as_deref());

                let ctx = cc.egui_ctx.clone();
                // Mobile scale: eframe web already maps CSS pixels to
                // egui points at any DPR (pixels_per_point), so the
                // logical width is the CSS width (~390pt on a phone).
                // 1.1x zoom on narrow screens so fonts and touch
                // targets clear mobile sizes (logical ~355pt).
                // (Dividing by DPR here made the UI a third of CSS
                // size on DPR-3 phones and broke pointer mapping.)
                if let Some(w) = web_sys::window() {
                    let css_w = w.inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(1200.0);
                    let zoom = if css_w < 700.0 { 1.1 } else { 1.0 };
                    ctx.set_zoom_factor(zoom as f32);
                    let _ = js_sys::Reflect::set(&w, &"__ytmZoom".into(), &zoom.into());
                    // Some browsers' ResizeObserver reports the canvas
                    // backing store in CSS pixels, not device pixels
                    // (headless Chromium does); eframe then divides by
                    // DPR again and the UI balloons 3x. Measure the
                    // actual backing store once it settles and set the
                    // zoom that yields the target logical width either
                    // way. Pointer mapping follows the same zoom.
                    let ctx2 = ctx.clone();
                    wasm_bindgen_futures::spawn_local(async move {
                        for _ in 0..50 {
                            webtime::sleep(std::time::Duration::from_millis(200)).await;
                            let Some(w) = web_sys::window() else { return };
                            let Some(canvas) = w
                                .document()
                                .and_then(|d| d.get_element_by_id("ytm-canvas"))
                                .and_then(|e| e.dyn_into::<web_sys::HtmlCanvasElement>().ok())
                            else {
                                return;
                            };
                            let css_w = w.inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(1200.0);
                            let css_h = w.inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(800.0);
                            let dpr = w.device_pixel_ratio().max(1.0);
                            if css_w < 100.0 {
                                continue;
                            }
                            // Backing store in CSS pixels while DPR > 1:
                            // size it in device pixels ourselves (the
                            // content-box observer won't fire again).
                            let want_w = (css_w * dpr).round() as u32;
                            let want_h = (css_h * dpr).round() as u32;
                            if canvas.width().abs_diff(want_w) > 2 {
                                canvas.set_width(want_w);
                                canvas.set_height(want_h);
                                ctx2.request_repaint();
                            }
                            let backing = canvas.width() as f64;
                            let target = if css_w < 700.0 { css_w / 1.1 } else { css_w };
                            let zoom = backing / (dpr * target);
                            if (ctx2.zoom_factor() as f64 - zoom).abs() > 0.01 {
                                ctx2.set_zoom_factor(zoom as f32);
                                let _ = js_sys::Reflect::set(&w, &"__ytmZoom".into(), &zoom.into());
                                ctx2.request_repaint();
                            }
                        }
                    });
                }
                theme::install_style(&ctx);
                theme::install_fonts(&ctx, "inter", &[]);
                theme::warm_fonts(&ctx);

                // Background work wakes the UI through this; set once the context exists.
                static CTX: OnceLock<egui::Context> = OnceLock::new();
                let _ = CTX.set(ctx.clone());
                let wake = || {
                    if let Some(c) = CTX.get() {
                        c.request_repaint();
                    }
                };

                let volume = cc
                    .storage
                    .and_then(|s| s.get_string("volume"))
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(0.8f32);
                // The slider is logarithmic unless turned off. A volume saved before that
                // existed was linear: move it to where it sounds the same.
                let log_setting = cc.storage.and_then(|s| s.get_string("log_volume"));
                let log_volume = log_setting.as_deref().is_none_or(|v| v == "1");
                let volume = if log_setting.is_none() { volume.cbrt() } else { volume };

                let device = destination::Destination::parse(&cc.storage.and_then(|s| s.get_string("output_device")).unwrap_or_default());
                // Before the audio engine, which looks for picked network speakers if it may.
                destination::set_allowed(cc.storage.and_then(|s| s.get_string("local_network")).is_some_and(|v| v == "1"));

                let (audio_tx, audio_rx) = crossbeam_channel::unbounded();
                let audio = audio::spawn(volume, log_volume, device, audio_tx, wake);

                let (resp_tx, resp_rx) = crossbeam_channel::unbounded();
                let backend = backend::Backend::new(data_dir(), resp_tx, audio.clone(), Arc::new(wake))?;

                egui_extras::install_image_loaders(&ctx);
                ctx.add_bytes_loader(Arc::new(images::HttpImages::new(backend.clone())));

                let (media_tx, media_rx) = crossbeam_channel::unbounded();
                let media = Some(media::Media::new(None, media_tx, media::Direct::new(audio.clone()), wake));

                // The animated background needs the GPU context; without it the UI falls
                // back to a flat gradient.
                if let Some(gl) = &cc.gl {
                    shader::install_glass(gl);
                }
                let bg = match (&cc.gl, &cc.wgpu_render_state) {
                    (Some(gl), _) => shader::Background::new(gl).map_err(|e| log::warn!("background shader unavailable: {e:#}")).ok(),
                    (_, Some(rs)) => Some(shader::Background::new_wgpu(rs)),
                    _ => None,
                };

                Ok(Box::new(ui::App::new(
                    backend,
                    audio,
                    ui::Channels { resp_rx, audio_rx, media_rx },
                    media,
                    bg,
                    cc.storage,
                    language,
                )))
            }),
        )
        .await;
}
