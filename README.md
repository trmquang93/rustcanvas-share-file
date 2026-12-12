# rustcanvas-share-file

Share a file from a [rustcanvas](https://github.com/trmquang93/rustcanvas) app through the system share sheet. The
built-in `share` plugin takes text only; this one takes a file Rust wrote (a PDF, an image, a CSV).

| Call | What it does |
|-|-|
| `share(cx, path, mime, name)` | shows the share sheet for the file at `path`, under the file name `name` |

It answers in `App::on_host` with a `reply` once the sheet is up, or a `fail` when it could not be shown (no such file,
or a host without the native half).

## Install

Rust:

```toml
[dependencies]
rustcanvas = "0.2"
rustcanvas-share-file = "0.1"
```

Add the plugin in `App::plugins`:

```rust
Plugins::builtin().with(rustcanvas_share_file::Files::default())
```

iOS: add the Swift package `https://github.com/trmquang93/rustcanvas-share-file` (from `0.1.0`), product
`RustCanvasShareFile`, then

```swift
// next to the built-in plugins
let plugins: [RustCanvasPlugin] = rustCanvasBuiltins() + [FilesPlugin()]
```

Android: add `maven { url = uri("https://jitpack.io") }` to the repositories, then

```kotlin
implementation("com.github.trmquang93:rustcanvas-share-file:v0.1.0")
```

and `FilesPlugin()` (`io.github.trmquang93.rustcanvas.sharefile`) next to the built-in plugins. An app that keeps its
own copy of the plugin kit substitutes it for `com.github.trmquang93:RustCanvasPluginKit-Android`.

## Use

```rust
use rustcanvas::{Cx, PluginEvent};
use rustcanvas_share_file::share;

struct State {
    token: u64,
}

// `path` is a file the app wrote in its own data folder
fn export(state: &mut State, path: &str, cx: &mut Cx) {
    state.token = share(cx, path, "application/pdf", "Report.pdf");
}

// in `App::on_host`
fn on_host(state: &mut State, event: PluginEvent, cx: &mut Cx) -> bool {
    if event.token() != Some(state.token) {
        return false;
    }
    if event.name == "fail" {
        cx.share("The report as text"); // no file sharing here: fall back to text
    }
    true
}
```

## Platform notes

| | iOS | Android |
|-|-|-|
| Sheet | `UIActivityViewController` (popover on iPad) | `ACTION_SEND` chooser |
| File type | read from the name's extension | `mime` |
| Name | copied to `tmp/share/<name>` when it differs from the file's own | copied to `cache/rustcanvas-share/<name>` |

The library's manifest declares the `FileProvider` (`<applicationId>.rustcanvas.sharefile`); it exposes only that cache
folder. Nothing to add to the app's manifest.

## Development

```sh
cargo test && cargo fmt --check && cargo clippy --all-targets -- -D warnings
swift build
cd android && ./gradlew assembleDebug
```

## License

MIT OR Apache-2.0.
