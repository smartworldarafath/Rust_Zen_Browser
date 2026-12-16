use std::process::Command;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_zen-rs")
}

#[test]
fn cli_version_succeeds() {
    let out = Command::new(bin())
        .arg("--version")
        .output()
        .expect("run --version");
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("zen-rs"));
}

#[test]
fn cli_smoke_test_passes() {
    let out = Command::new(bin())
        .arg("--smoke-test")
        .output()
        .expect("run --smoke-test");
    assert!(out.status.success());
    let json: serde_json::Value =
        serde_json::from_slice(&out.stdout).expect("parse smoke-test JSON");
    assert_eq!(json["status"], "ok");
    assert_eq!(json["workspaces"], 3);
    assert_eq!(json["essentials"], 4);
    assert_eq!(json["gradient_stops"], 12);
    assert_eq!(json["ad_blocked"], true);
    assert_eq!(json["icon_valid"], true);
    assert_eq!(json["folders_supported"], true);
    assert!(json["top_bar_html_bytes"].as_u64().unwrap_or(0) > 1000);
    assert!(json["settings_html_bytes"].as_u64().unwrap_or(0) > 1000);
}

#[test]
fn cli_gradient_css_generates_oklab_stops() {
    let out = Command::new(bin())
        .args(["--gradient-css", "9,9,29", "21,9,28"])
        .output()
        .expect("run --gradient-css");
    assert!(out.status.success());
    let css = String::from_utf8_lossy(&out.stdout);
    assert!(css.starts_with("linear-gradient(-30deg, "));
    assert_eq!(css.matches("rgb(").count(), 12);
}

#[test]
fn cli_check_url_blocks_ad_script() {
    let out = Command::new(bin())
        .args([
            "--check-url",
            "https://pagead2.googlesyndication.com/pagead/js/adsbygoogle.js",
            "--source",
            "https://news.ycombinator.com/",
        ])
        .output()
        .expect("run --check-url");
    assert!(out.status.success());
    let json: serde_json::Value =
        serde_json::from_slice(&out.stdout).expect("parse check-url JSON");
    assert_eq!(json["decision"]["blocked"], true);
}
