use std::fs;
use std::process::{self, Command};

#[test]
fn minimized_windows_keep_their_previews() {
    let dir = std::env::temp_dir().join(format!("smooth-previews-{}", process::id()));
    fs::create_dir(&dir).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_smooth")).args(["--render", "layers"]).arg(&dir).args(["switcher", "windows", "media-preview"]).output().unwrap();
    let layers = fs::read(dir.join("layers.json"));
    fs::remove_dir_all(dir).unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let views: serde_json::Value = serde_json::from_slice(&layers.unwrap()).unwrap();

    // The demo minimizes Notes window 63 and player 401, which also has cover art.
    let ids = |name: &str| views[name]["windows"].as_array().unwrap().iter().map(|w| w["id"].as_i64().unwrap()).collect::<Vec<_>>();
    assert_eq!(ids("switcher"), [1, 21, 41, 42, 61, 62, 63]);
    assert_eq!(ids("windows"), [61, 62, 63]);
    assert_eq!(ids("media-preview"), [401]);
}
