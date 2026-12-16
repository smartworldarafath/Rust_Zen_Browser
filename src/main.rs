#![forbid(unsafe_code)]

mod browser;
mod gradient;
mod icon;
mod shields;
mod ui;
mod workspace;

use clap::Parser;
use serde::Serialize;

use crate::gradient::{generate_css_gradient, parse_rgb_triple, WorkspaceTheme};
use crate::shields::{resolve_omnibox, BlockDecision, ShieldsEngine, DEFAULT_SEARCH_TEMPLATE};
use crate::ui::{
    bookmarks_html, history_html, newtab_html, settings_html, shields_html, sidebar_html,
    theme_html, top_bar_html,
};
use crate::workspace::ZenState;

#[derive(Debug, Parser)]
#[command(
    name = "zen-rs",
    version,
    about = "Zen Browser-inspired pure-Rust Windows browser powered by WebView2, Zen OKLab gradients, and adblock-rust"
)]
struct Cli {
    /// Optional initial URL or search query to open in the browser window
    url: Option<String>,

    /// Evaluate a URL against Zen-RS Shields and print JSON
    #[arg(long, value_name = "URL")]
    check_url: Option<String>,

    /// Source page URL used when evaluating --check-url
    #[arg(long, value_name = "SOURCE_URL")]
    source: Option<String>,

    /// Resource type used when evaluating --check-url
    #[arg(long, default_value = "script")]
    resource_type: String,

    /// Generate Zen's 12-stop OKLab CSS gradient from two RGB triples (e.g. --gradient-css 9,9,29 21,9,28)
    #[arg(long, num_args = 2, value_names = ["RGB1", "RGB2"])]
    gradient_css: Option<Vec<String>>,

    /// Run headless self-checks on Zen OKLab gradients, workspaces, Shields, and UI HTML, then exit
    #[arg(long)]
    smoke_test: bool,
}

#[derive(Debug, Serialize)]
struct CheckUrlReport {
    input_url: String,
    resolved_url: String,
    stripped_url: String,
    tracking_params_stripped: usize,
    final_url: String,
    https_upgraded: bool,
    decision: BlockDecision,
    cosmetic_css_bytes: usize,
}

#[derive(Debug, Serialize)]
struct SmokeTestReport {
    status: &'static str,
    workspaces: usize,
    essentials: usize,
    rule_count: usize,
    ad_blocked: bool,
    tracking_params_stripped: usize,
    https_upgraded: bool,
    gradient_stops: usize,
    sidebar_html_bytes: usize,
    top_bar_html_bytes: usize,
    icon_valid: bool,
    folders_supported: bool,
    newtab_html_bytes: usize,
    theme_html_bytes: usize,
    shields_html_bytes: usize,
    bookmarks_html_bytes: usize,
    history_html_bytes: usize,
    settings_html_bytes: usize,
}

fn run_check_url(input_url: &str, source: Option<&str>, resource_type: &str) -> CheckUrlReport {
    let mut engine = ShieldsEngine::new();
    let resolved = resolve_omnibox(input_url, DEFAULT_SEARCH_TEMPLATE);
    let (stripped, tracking_params_stripped) = engine.strip_tracking_params(&resolved);
    let (final_url, https_upgraded) = engine.upgrade_to_https(&stripped);
    let effective_source = source.unwrap_or(&final_url);
    let decision = engine.check_request(&final_url, effective_source, resource_type);
    let cosmetic_css_bytes = engine.cosmetic_css(&final_url).len();

    CheckUrlReport {
        input_url: input_url.to_string(),
        resolved_url: resolved,
        stripped_url: stripped,
        tracking_params_stripped,
        final_url,
        https_upgraded,
        decision,
        cosmetic_css_bytes,
    }
}

fn run_smoke_test() -> SmokeTestReport {
    let mut engine = ShieldsEngine::new();
    let state = ZenState::load_from(
        std::env::temp_dir().join(format!("zen_rs_smoke_{}.json", std::process::id())),
    );

    let ad_blocked = engine
        .check_request(
            "https://pagead2.googlesyndication.com/pagead/js/adsbygoogle.js",
            "https://news.ycombinator.com/",
            "script",
        )
        .blocked;

    let (stripped, tracking_params_stripped) =
        engine.strip_tracking_params("http://example.com/?utm_source=ads&fbclid=123&q=zen");
    let (_, https_upgraded) = engine.upgrade_to_https(&stripped);
    let grad = generate_css_gradient(&state.active_workspace().theme);

    let topbar = top_bar_html();
    let sidebar = sidebar_html();
    let settings_page = settings_html(&state, &engine);
    let icon_valid = icon::build_zen_icon().is_some();

    assert!(ad_blocked);
    assert_eq!(tracking_params_stripped, 2);
    assert!(https_upgraded);
    assert_eq!(grad.matches("rgb(").count(), gradient::GRADIENT_STOPS);
    assert!(topbar.contains("__updateTopBar"));
    assert!(sidebar.contains("zen-progress-bar-long-load"));
    assert!(settings_page.contains("Browser Settings"));
    assert!(icon_valid);

    SmokeTestReport {
        status: "ok",
        workspaces: state.workspaces.len(),
        essentials: state.essentials.len(),
        rule_count: engine.rule_count(),
        ad_blocked,
        tracking_params_stripped,
        https_upgraded,
        gradient_stops: gradient::GRADIENT_STOPS,
        sidebar_html_bytes: sidebar.len(),
        top_bar_html_bytes: topbar.len(),
        icon_valid,
        folders_supported: true,
        newtab_html_bytes: newtab_html(&state, &engine).len(),
        theme_html_bytes: theme_html(&state).len(),
        shields_html_bytes: shields_html(
            &state,
            &engine,
            "https://example.com/",
            &engine.recent_blocks(),
        )
        .len(),
        bookmarks_html_bytes: bookmarks_html(&state).len(),
        history_html_bytes: history_html(&state).len(),
        settings_html_bytes: settings_page.len(),
    }
}

fn main() {
    let cli = Cli::parse();

    if cli.smoke_test {
        let report = run_smoke_test();
        println!(
            "{}",
            serde_json::to_string_pretty(&report).expect("serialize smoke test report")
        );
        return;
    }

    if let Some(pair) = cli.gradient_css.as_deref() {
        let c1 = parse_rgb_triple(&pair[0]).unwrap_or_else(|e| {
            eprintln!("error: {e}");
            std::process::exit(2);
        });
        let c2 = parse_rgb_triple(&pair[1]).unwrap_or_else(|e| {
            eprintln!("error: {e}");
            std::process::exit(2);
        });
        let theme = WorkspaceTheme {
            name: "CLI".to_string(),
            stops: vec![c1, c2],
            angle: -30,
            opacity: 0.72,
            grain: 0.625,
            dark_mode: true,
        };
        println!("{}", generate_css_gradient(&theme));
        return;
    }

    if let Some(url) = cli.check_url.as_deref() {
        let report = run_check_url(url, cli.source.as_deref(), &cli.resource_type);
        println!(
            "{}",
            serde_json::to_string_pretty(&report).expect("serialize check-url report")
        );
        return;
    }

    browser::run(cli.url);
}
