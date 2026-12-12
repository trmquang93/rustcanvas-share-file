//! Share a file through the system share sheet from [rustcanvas](https://github.com/trmquang93/rustcanvas) apps.
//!
//! The built-in `share` plugin takes text only. Here Rust writes a file (a PDF, an image, a CSV) and the native half
//! (`UIActivityViewController` on iOS, `ACTION_SEND` with a `FileProvider` on Android) hands it to another app.
use rustcanvas::plugin::Fake;
use rustcanvas::{Cx, Plugin, PluginCall, Requires};
use serde_json::{json, Value};
use std::any::Any;

/// Namespace of every call and event. Equal to `ns` in `rustcanvas-plugin.toml` and in the Swift and Kotlin halves.
pub const NS: &str = "files";
/// Wire version. Equal to `api` in `rustcanvas-plugin.toml` and in both native halves; bump it when ops or json change.
pub const API: u32 = 1;

/// Shows the share sheet for the file at `path`, with `share {path, mime, name}`.
///
/// `path` is a file the app wrote in its own data folder. `name` is the file name the receiving app sees; an empty
/// name keeps the one in `path`. `mime` is the file's type (`application/pdf`); iOS reads the type from the name, so
/// give it the matching extension.
///
/// The returned token comes back in `App::on_host` as a `reply` once the sheet is up, or as a `fail` when it could not
/// be shown (no such file, or a host without the native half): fall back to sharing text with `cx.share` there.
pub fn share(cx: &mut Cx, path: &str, mime: &str, name: &str) -> u64 {
    cx.plugin(NS)
        .call("share", json!({ "path": path, "mime": mime, "name": name }))
}

/// The Rust half: `Plugins::builtin().with(Files::default())`.
///
/// It is optional: a host without the native half starts anyway, and every [`share`] fails.
///
/// Headless it is a fake that records what was shared and replies as if the sheet came up.
#[derive(Default)]
pub struct Files {
    /// The arguments of every `share` call the fake received.
    pub shared: Vec<Value>,
}

impl Plugin for Files {
    fn ns(&self) -> &'static str {
        NS
    }
    fn api(&self) -> u32 {
        API
    }
    fn requires(&self) -> Requires {
        Requires {
            rustcanvas_api: 1,
            required: false,
        }
    }
    fn fake(&mut self, call: &PluginCall, fx: &mut Fake) {
        match call.op.as_str() {
            "share" => {
                self.shared.push(call.value());
                fx.reply(call.token, json!({}));
            }
            other => fx.fail(call.token, &format!("unknown op '{other}'")),
        }
    }
    fn state(&self) -> Value {
        json!({ "shared": self.shared })
    }
    fn as_any(&mut self) -> &mut dyn Any {
        self
    }
}
