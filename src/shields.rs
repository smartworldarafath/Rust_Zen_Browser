use std::collections::{HashMap, VecDeque};
use std::path::Path;

use adblock::cosmetic_filter_cache::ProceduralOrActionFilter;
use adblock::lists::{parse_filters, FilterSet, ParseOptions};
use adblock::request::Request;
use adblock::Engine;
use serde::{Deserialize, Serialize};
use url::{form_urlencoded, Url};

pub const DEFAULT_SEARCH_TEMPLATE: &str = "https://duckduckgo.com/?q={query}";

const MAX_RECENT_BLOCKS: usize = 100;

const TRACKING_PARAMS: &[&str] = &[
    "utm_source",
    "utm_medium",
    "utm_campaign",
    "utm_term",
    "utm_content",
    "utm_id",
    "fbclid",
    "gclid",
    "dclid",
    "gbraid",
    "wbraid",
    "msclkid",
    "yclid",
    "mc_cid",
    "mc_eid",
    "igshid",
    "_hsenc",
    "_hsmi",
    "mkt_tok",
    "vero_id",
    "ref_src",
];

const GUARD_HOST_PATTERNS: &[&str] = &[
    "doubleclick.net",
    "googlesyndication.com",
    "googleadservices.com",
    "adservice.google.com",
    "adnxs.com",
    "amazon-adsystem.com",
    "taboola.com",
    "outbrain.com",
    "criteo.com",
    "criteo.net",
    "pubmatic.com",
    "rubiconproject.com",
    "openx.net",
    "scorecardresearch.com",
    "hotjar.com",
    "mixpanel.com",
    "segment.io",
    "segment.com",
    "connect.facebook.net/en_US/fbevents.js",
    "google-analytics.com",
    "googletagmanager.com",
    "ads.twitter.com",
    "analytics.tiktok.com",
    "bat.bing.com",
    "quantserve.com",
    "adsafeprotected.com",
    "moatads.com",
    "chartbeat.com",
];

pub const BUILTIN_RULES: &str = r#"! Built-in Zen-RS privacy & adblocking ruleset
||doubleclick.net^
||googlesyndication.com^
||pagead2.googlesyndication.com^
||tpc.googlesyndication.com^
||googleadservices.com^
||adservice.google.com^
||securepubads.g.doubleclick.net^
||stats.g.doubleclick.net^
||adnxs.com^
||amazon-adsystem.com^
||taboola.com^
||outbrain.com^
||criteo.com^
||criteo.net^
||pubmatic.com^
||rubiconproject.com^
||openx.net^
||scorecardresearch.com^
||hotjar.com^
||mixpanel.com^
||segment.io^
||segment.com^
||connect.facebook.net/en_US/fbevents.js^
||google-analytics.com^
||googletagmanager.com^
||ads.twitter.com^
||analytics.tiktok.com^
||bat.bing.com^
||quantserve.com^
||adsafeprotected.com^
||moatads.com^
||chartbeat.com^
||sentry.io^$third-party
||newrelic.com^$third-party
||js-agent.newrelic.com^
##.ad-banner
##.ad-container
##.advertisement
##.sponsored-content
##[data-ad-slot]
##ins.adsbygoogle
"#;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BlockDecision {
    pub blocked: bool,
    pub filter: Option<String>,
    pub exception: Option<String>,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RecentBlock {
    pub url: String,
    pub source: String,
    pub filter: String,
}

pub struct ShieldsEngine {
    engine: Engine,
    rule_count: usize,
    pub global_enabled: bool,
    pub https_upgrade: bool,
    pub strip_tracking: bool,
    pub site_overrides: HashMap<String, bool>,
    pub ads_blocked: u64,
    pub trackers_stripped: u64,
    pub https_upgrades: u64,
    recent_blocks: VecDeque<RecentBlock>,
}

impl Default for ShieldsEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl ShieldsEngine {
    pub fn new() -> Self {
        Self::from_rules_text(BUILTIN_RULES)
    }

    pub fn from_rules_text(rules_text: &str) -> Self {
        let (engine, rule_count) = build_engine(rules_text);
        Self {
            engine,
            rule_count,
            global_enabled: true,
            https_upgrade: true,
            strip_tracking: true,
            site_overrides: HashMap::new(),
            ads_blocked: 0,
            trackers_stripped: 0,
            https_upgrades: 0,
            recent_blocks: VecDeque::with_capacity(MAX_RECENT_BLOCKS),
        }
    }

    pub fn load_user_rules_file(&mut self, path: &Path) -> std::io::Result<usize> {
        let extra = std::fs::read_to_string(path)?;
        let combined = format!("{BUILTIN_RULES}\n{extra}");
        let (engine, rule_count) = build_engine(&combined);
        self.rule_count = rule_count;
        self.engine = engine;
        Ok(self.rule_count)
    }

    pub fn rule_count(&self) -> usize {
        self.rule_count
    }

    pub fn is_enabled_for_host(&self, host: Option<&str>) -> bool {
        if !self.global_enabled {
            return false;
        }
        if let Some(h) = host {
            if let Some(&override_val) = self.site_overrides.get(&h.to_ascii_lowercase()) {
                return override_val;
            }
        }
        true
    }

    pub fn set_site_override(&mut self, host: &str, enabled: Option<bool>) {
        let key = host.to_ascii_lowercase();
        match enabled {
            Some(val) => {
                self.site_overrides.insert(key, val);
            }
            None => {
                self.site_overrides.remove(&key);
            }
        }
    }

    pub fn record_external_block(&mut self, url: &str, source: &str, filter: &str) {
        self.ads_blocked += 1;
        if self.recent_blocks.len() == MAX_RECENT_BLOCKS {
            self.recent_blocks.pop_back();
        }
        self.recent_blocks.push_front(RecentBlock {
            url: url.to_string(),
            source: source.to_string(),
            filter: filter.to_string(),
        });
    }

    pub fn recent_blocks(&self) -> Vec<RecentBlock> {
        self.recent_blocks.iter().cloned().collect()
    }

    pub fn check_request(
        &mut self,
        url: &str,
        source_url: &str,
        request_type: &str,
    ) -> BlockDecision {
        let source_host = host_of(source_url);
        if !self.is_enabled_for_host(source_host.as_deref()) {
            return BlockDecision {
                blocked: false,
                filter: None,
                exception: None,
                reason: "shields_disabled".to_string(),
            };
        }

        let effective_source = if source_url.trim().is_empty() {
            url
        } else {
            source_url
        };

        let Ok(req) = Request::new(url, effective_source, request_type, "GET") else {
            return BlockDecision {
                blocked: false,
                filter: None,
                exception: None,
                reason: "unparsed_url".to_string(),
            };
        };

        let result = self.engine.check_network_request(&req);
        let filter_str = result.filter.as_ref().and_then(|f| f.raw_line.clone());
        let exception_str = result.exception.as_ref().and_then(|e| e.raw_line.clone());
        let blocked = result.should_block();

        if blocked {
            let label = filter_str
                .clone()
                .unwrap_or_else(|| "adblock-rule".to_string());
            self.record_external_block(url, effective_source, &label);
        }

        BlockDecision {
            blocked,
            filter: filter_str,
            exception: exception_str,
            reason: if blocked {
                "adblock_rule".to_string()
            } else {
                "allowed".to_string()
            },
        }
    }

    pub fn cosmetic_css(&self, url: &str) -> String {
        let resources = self.engine.url_cosmetic_resources(url);
        let mut css_parts = Vec::new();

        let mut selectors: Vec<String> = resources.hide_selectors.iter().cloned().collect();
        if !resources.generichide {
            let common_classes = [
                "ad-banner",
                "ad-container",
                "advertisement",
                "sponsored-content",
                "adsbygoogle",
            ];
            let common_ids = ["ad-banner", "sponsored"];
            selectors.extend(self.engine.hidden_class_id_selectors(
                common_classes,
                common_ids,
                &resources.exceptions,
            ));
        }

        if !selectors.is_empty() {
            selectors.sort_unstable();
            selectors.dedup();
            css_parts.push(format!(
                "{} {{ display: none !important; }}",
                selectors.join(", ")
            ));
        }

        let mut procedural: Vec<&str> = resources
            .procedural_actions
            .iter()
            .map(String::as_str)
            .collect();
        procedural.sort_unstable();
        for raw in procedural {
            if let Ok(parsed) = serde_json::from_str::<ProceduralOrActionFilter>(raw) {
                if let Some((selector, style)) = parsed.as_css() {
                    css_parts.push(format!("{selector} {{ {style} }}"));
                }
            }
        }

        css_parts.join("\n")
    }

    pub fn strip_tracking_params(&mut self, input_url: &str) -> (String, usize) {
        if !self.strip_tracking {
            return (input_url.to_string(), 0);
        }

        let Ok(mut parsed) = Url::parse(input_url) else {
            return (input_url.to_string(), 0);
        };

        if parsed.scheme() != "http" && parsed.scheme() != "https" {
            return (input_url.to_string(), 0);
        }

        let pairs: Vec<(String, String)> = parsed
            .query_pairs()
            .map(|(k, v)| (k.into_owned(), v.into_owned()))
            .collect();

        if pairs.is_empty() {
            return (input_url.to_string(), 0);
        }

        let mut kept = Vec::with_capacity(pairs.len());
        let mut stripped = 0usize;
        for (k, v) in pairs {
            if TRACKING_PARAMS.contains(&k.to_ascii_lowercase().as_str()) {
                stripped += 1;
            } else {
                kept.push((k, v));
            }
        }

        if stripped == 0 {
            return (input_url.to_string(), 0);
        }

        if kept.is_empty() {
            parsed.set_query(None);
        } else {
            let mut ser = form_urlencoded::Serializer::new(String::new());
            for (k, v) in &kept {
                ser.append_pair(k, v);
            }
            let new_q = ser.finish();
            parsed.set_query(Some(&new_q));
        }

        self.trackers_stripped += stripped as u64;
        (parsed.into(), stripped)
    }

    pub fn upgrade_to_https(&mut self, input_url: &str) -> (String, bool) {
        if !self.https_upgrade {
            return (input_url.to_string(), false);
        }

        let Ok(mut parsed) = Url::parse(input_url) else {
            return (input_url.to_string(), false);
        };

        if parsed.scheme() != "http" {
            return (input_url.to_string(), false);
        }

        let Some(host) = parsed.host_str() else {
            return (input_url.to_string(), false);
        };

        let lower = host.to_ascii_lowercase();
        if lower == "localhost"
            || lower == "127.0.0.1"
            || lower == "[::1]"
            || lower == "::1"
            || lower.ends_with(".local")
        {
            return (input_url.to_string(), false);
        }

        if parsed.set_scheme("https").is_ok() {
            self.https_upgrades += 1;
            (parsed.into(), true)
        } else {
            (input_url.to_string(), false)
        }
    }

    pub fn blocked_hosts_json(&self) -> String {
        serde_json::to_string(GUARD_HOST_PATTERNS).unwrap_or_else(|_| "[]".to_string())
    }
}

fn build_engine(rules_text: &str) -> (Engine, usize) {
    let opts = ParseOptions::default();
    let (network, cosmetic) = parse_filters(rules_text.lines(), true, opts);
    let rule_count = network.len() + cosmetic.len();

    let mut filter_set = FilterSet::new(true);
    filter_set.add_filter_list(rules_text.to_string(), opts);
    (Engine::new_with_filter_set(filter_set), rule_count)
}

pub fn host_of(raw_url: &str) -> Option<String> {
    Url::parse(raw_url)
        .ok()
        .and_then(|u| u.host_str().map(|h| h.to_ascii_lowercase()))
}

pub fn resolve_omnibox(input: &str, search_template: &str) -> String {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return "zen-rs://newtab".to_string();
    }

    if trimmed.starts_with("zen-rs://") || trimmed.starts_with("about:") {
        return trimmed.to_string();
    }

    if (trimmed.starts_with("http://") || trimmed.starts_with("https://"))
        && Url::parse(trimmed).is_ok()
    {
        return trimmed.to_string();
    }

    if !trimmed.contains(char::is_whitespace) {
        let is_local = trimmed == "localhost"
            || trimmed.starts_with("localhost:")
            || trimmed.starts_with("localhost/")
            || trimmed.starts_with("127.0.0.1")
            || trimmed.starts_with("[::1]");

        if is_local {
            let candidate = format!("http://{trimmed}");
            if Url::parse(&candidate).is_ok() {
                return candidate;
            }
        }

        if trimmed.contains('.') {
            let candidate = format!("https://{trimmed}");
            if let Ok(parsed) = Url::parse(&candidate) {
                if let Some(host) = parsed.host_str() {
                    if host.contains('.') && !host.starts_with('.') && !host.ends_with('.') {
                        return candidate;
                    }
                }
            }
        }
    }

    let encoded: String = form_urlencoded::byte_serialize(trimmed.as_bytes()).collect();
    let template = if search_template.contains("{query}") {
        search_template
    } else {
        DEFAULT_SEARCH_TEMPLATE
    };
    template.replace("{query}", &encoded)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_known_ad_and_tracker_requests() {
        let mut shields = ShieldsEngine::new();
        assert!(shields.rule_count() >= 30);

        let ad = shields.check_request(
            "https://pagead2.googlesyndication.com/pagead/js/adsbygoogle.js",
            "https://news.ycombinator.com/",
            "script",
        );
        assert!(ad.blocked);

        let ok = shields.check_request(
            "https://www.rust-lang.org/",
            "https://www.rust-lang.org/",
            "document",
        );
        assert!(!ok.blocked);
    }

    #[test]
    fn strips_tracking_and_upgrades_http() {
        let mut shields = ShieldsEngine::new();
        let (clean, n) =
            shields.strip_tracking_params("http://example.com/?utm_source=x&fbclid=1&q=zen");
        assert_eq!(n, 2);
        let (up, changed) = shields.upgrade_to_https(&clean);
        assert!(changed);
        assert_eq!(up, "https://example.com/?q=zen");
    }

    #[test]
    fn extracts_cosmetic_css() {
        let shields = ShieldsEngine::new();
        let css = shields.cosmetic_css("https://example.com/");
        assert!(css.contains(".ad-banner"));
    }

    #[test]
    fn resolves_omnibox_targets() {
        assert_eq!(
            resolve_omnibox("", DEFAULT_SEARCH_TEMPLATE),
            "zen-rs://newtab"
        );
        assert_eq!(
            resolve_omnibox("zen-rs://theme", DEFAULT_SEARCH_TEMPLATE),
            "zen-rs://theme"
        );
        assert_eq!(
            resolve_omnibox("example.com", DEFAULT_SEARCH_TEMPLATE),
            "https://example.com"
        );
        assert_eq!(
            resolve_omnibox("localhost:3000", DEFAULT_SEARCH_TEMPLATE),
            "http://localhost:3000"
        );
    }
}
