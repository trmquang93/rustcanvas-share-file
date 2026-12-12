//! A test-only app that uses the plugin, run through the same `Runtime` a device runs.
use rustcanvas::{App, Cx, Env, Insets, PluginEvent, Plugins, Rect, Runtime, Ui};
use rustcanvas_share_file::{share, Files, API, NS};
use serde_json::{json, Value};

#[derive(Clone, Debug, PartialEq)]
enum Action {
    Share,
}

#[derive(Default)]
struct Probe {
    token: Option<u64>,
    answered: Option<bool>,
}

impl App for Probe {
    type Action = Action;

    fn new(_: &Env) -> Self {
        Probe::default()
    }

    fn plugins() -> Plugins {
        Plugins::none().with(Files::default())
    }

    fn view(&self, ui: &mut Ui<Action>) {
        ui.hit_labeled(Rect::new(0.0, 0.0, 40.0, 40.0), "Share", Action::Share);
    }

    fn update(&mut self, _: Action, cx: &mut Cx) {
        self.token = Some(share(
            cx,
            "/data/report.pdf",
            "application/pdf",
            "Report.pdf",
        ));
    }

    fn on_host(&mut self, event: PluginEvent, _: &mut Cx) -> bool {
        if event.token() != self.token {
            return false;
        }
        self.answered = Some(event.name == "reply");
        true
    }

    fn state(&self) -> Value {
        json!({ "answered": self.answered })
    }

    fn action_id(action: &Action) -> String {
        format!("{action:?}")
    }

    fn parse_action(id: &str) -> Option<Action> {
        id.eq_ignore_ascii_case("Share").then_some(Action::Share)
    }
}

#[test]
fn share_sends_the_file_and_is_answered() {
    let mut rt = Runtime::<Probe>::new(std::env::temp_dir().to_str().unwrap());
    rt.resize(320.0, 640.0, Insets::default());
    let out: Value = serde_json::from_str(&rt.perform("Share")).unwrap();
    assert_eq!(out["ok"], true, "{out}");
    assert_eq!(
        rt.plugin::<Files>().unwrap().shared,
        [json!({ "path": "/data/report.pdf", "mime": "application/pdf", "name": "Report.pdf" })]
    );
    let described: Value = serde_json::from_str(&rt.describe()).unwrap();
    assert_eq!(described["state"]["answered"], true);
}

#[test]
fn the_wire_names_match_the_manifest() {
    let manifest = include_str!("../rustcanvas-plugin.toml");
    assert!(manifest.contains(&format!("ns = \"{NS}\"")));
    assert!(manifest.contains(&format!("api = {API}")));
    let swift = include_str!("../ios/Sources/RustCanvasShareFile/FilesPlugin.swift");
    assert!(swift.contains(&format!("let ns = \"{NS}\"")));
    let kotlin = include_str!(
        "../android/src/main/kotlin/io/github/trmquang93/rustcanvas/sharefile/FilesPlugin.kt"
    );
    assert!(kotlin.contains(&format!("override val ns = \"{NS}\"")));
}
