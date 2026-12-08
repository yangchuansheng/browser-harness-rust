//! Opt-in fail-closed CDP filter (`BH_CDP_DENY=tokens`) for browser tokens.

use std::fs;
use std::path::{Component, Path, PathBuf};

use serde_json::Value;

const TOKENS_DOMAINS: &[&str] = &[
    "Accessibility",
    "Animation",
    "CSS",
    "CacheStorage",
    "Console",
    "DOM",
    "DOMDebugger",
    "DOMSnapshot",
    "DOMStorage",
    "Debugger",
    "DeviceOrientation",
    "Emulation",
    "HeapProfiler",
    "IndexedDB",
    "Input",
    "Inspector",
    "LayerTree",
    "Log",
    "Media",
    "Memory",
    "Network",
    "Overlay",
    "Page",
    "Performance",
    "PerformanceTimeline",
    "Profiler",
    "Runtime",
    "Schema",
    "Storage",
    "WebAudio",
    "WebAuthn",
];

const TOKENS_METHODS: &[&str] = &[
    "Browser.getVersion",
    "Browser.getWindowForTarget",
    "Browser.getWindowBounds",
    "Browser.setWindowBounds",
    "Browser.grantPermissions",
    "Browser.resetPermissions",
    "Browser.setPermission",
    "Browser.setDownloadBehavior",
    "Browser.cancelDownload",
    "Target.getTargets",
    "Target.getTargetInfo",
    "Target.getBrowserContexts",
    "Target.attachToTarget",
    "Target.detachFromTarget",
    "Target.activateTarget",
    "Target.closeTarget",
    "Target.createTarget",
];

const TOKENS_DENIED_METHODS: &[&str] = &[
    "Network.setRequestInterception",
    "Network.loadNetworkResource",
    "Network.getResponseBody",
    "Network.getCookies",
    "Network.getAllCookies",
    "Storage.getCookies",
    "Network.getResponseBodyForInterception",
    "Network.takeResponseBodyForInterceptionAsStream",
    "Network.searchInResponseBody",
    "Network.streamResourceContent",
    "Network.replayXHR",
    "Network.getRequestPostData",
    "Page.getResourceContent",
    "Page.searchInResource",
    "Page.navigateToHistoryEntry",
    "Page.handleFileChooser",
];

const DENY_URL_METHODS: &[&str] = &["Page.navigate", "Target.createTarget"];

const DENY_SCHEMES: &[&str] = &[
    "chrome",
    "chrome-untrusted",
    "chrome-extension",
    "chrome-search",
    "edge",
    "brave",
    "devtools",
    "file",
    "view-source",
    "isolated-app",
];

const ATTACH_TYPES: &[&str] = &[
    "page",
    "iframe",
    "worker",
    "shared_worker",
    "service_worker",
];

const DOWNLOAD_METHODS: &[&str] = &["Browser.setDownloadBehavior", "Page.setDownloadBehavior"];

const TOKENS_DROPPED_EVENTS: &[&str] = &[
    "Network.requestIntercepted",
    "Network.webSocketWillSendHandshakeRequest",
];

const WIRE_HEADER_KEYS: &[&str] = &["requestHeaders", "requestHeadersText"];

pub fn blocked(what: &str) -> String {
    format!("{what} is blocked by BH_CDP_DENY=tokens (browser tokens are active)")
}

pub fn is_guarded_target_method(method: &str) -> bool {
    matches!(
        method,
        "Target.attachToTarget" | "Target.activateTarget" | "Target.closeTarget"
    )
}

pub fn url_scheme(url: &str) -> String {
    let trimmed = url.trim_matches(|ch: char| (ch as u32) <= 32);
    let cleaned: String = trimmed
        .chars()
        .filter(|ch| !matches!(ch, '\t' | '\r' | '\n'))
        .collect();
    match cleaned.split_once(':') {
        Some((scheme, _)) => scheme.to_ascii_lowercase(),
        None => String::new(),
    }
}

pub fn is_denied_scheme(scheme: &str) -> bool {
    DENY_SCHEMES.contains(&scheme)
}

fn expand_user_dir(raw: &str) -> PathBuf {
    if raw == "~" || raw.starts_with("~/") {
        if let Some(home) = std::env::var_os("HOME").filter(|value| !value.is_empty()) {
            let home_path = PathBuf::from(home);
            return if raw == "~" {
                home_path
            } else {
                home_path.join(&raw[2..])
            };
        }
    }
    PathBuf::from(raw)
}

fn resolve_realpath(path: &Path) -> Option<PathBuf> {
    let absolute = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir().ok()?.join(path)
    };

    let mut suffix = Vec::new();
    let mut current = absolute.as_path();
    let canonical_base = loop {
        if let Ok(resolved) = fs::canonicalize(current) {
            break resolved;
        }
        let Some(name) = current.file_name() else {
            return None;
        };
        suffix.push(name.to_os_string());
        let Some(parent) = current.parent() else {
            return None;
        };
        current = parent;
    };

    let mut resolved = canonical_base;
    for component_name in suffix.into_iter().rev() {
        let candidate = resolved.join(&component_name);
        if let Ok(canonical_candidate) = fs::canonicalize(&candidate) {
            resolved = canonical_candidate;
        } else {
            resolved = normalize_lexical(&candidate);
        }
    }
    Some(normalize_lexical(&resolved))
}

fn normalize_lexical(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

pub fn paths_under(files: Option<&Value>, root: Option<&str>) -> bool {
    let Some(root) = root.filter(|value| !value.is_empty()) else {
        return false;
    };
    let Some(entries) = files.and_then(Value::as_array) else {
        return false;
    };
    let Some(resolved_root) = resolve_realpath(&expand_user_dir(root)) else {
        return false;
    };
    for entry in entries {
        let Some(raw_path) = entry.as_str() else {
            return false;
        };
        let candidate = Path::new(raw_path);
        if !candidate.is_absolute() {
            return false;
        }
        let Some(resolved_candidate) = resolve_realpath(candidate) else {
            return false;
        };
        if !resolved_candidate.starts_with(&resolved_root) {
            return false;
        }
    }
    true
}

fn is_truthy_json(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(flag) => *flag,
        Value::Number(num) => num.as_f64().is_some_and(|n| n != 0.0),
        Value::String(text) => !text.is_empty(),
        Value::Array(items) => !items.is_empty(),
        Value::Object(map) => !map.is_empty(),
    }
}

pub fn cdp_denied(method: &str, params: &Value) -> Option<String> {
    let upload_dir = std::env::var("BH_UPLOAD_DIR").ok();
    let download_dir = std::env::var("BH_DOWNLOAD_DIR").ok();
    cdp_denied_with_dirs(
        method,
        params,
        upload_dir.as_deref(),
        download_dir.as_deref(),
    )
}

pub fn cdp_denied_with_dirs(
    method: &str,
    params: &Value,
    upload_dir: Option<&str>,
    download_dir: Option<&str>,
) -> Option<String> {
    let Some(object) = params.as_object() else {
        return Some(blocked(&format!("{method} with non-object params")));
    };
    let domain = method.split('.').next().unwrap_or("");
    if TOKENS_DENIED_METHODS.contains(&method)
        || !(TOKENS_DOMAINS.contains(&domain) || TOKENS_METHODS.contains(&method))
    {
        return Some(blocked(method));
    }
    if DENY_URL_METHODS.contains(&method) {
        let url = match object.get("url") {
            None => "",
            Some(Value::String(text)) => text.as_str(),
            Some(_) => return Some(blocked(&format!("{method} with a non-string url"))),
        };
        let scheme = url_scheme(url);
        if is_denied_scheme(&scheme) {
            return Some(blocked(&format!("{method} to {scheme}: URLs")));
        }
    }
    if method == "DOM.setFileInputFiles" && !paths_under(object.get("files"), upload_dir) {
        return Some(blocked(&format!("{method} outside BH_UPLOAD_DIR")));
    }
    if method == "Input.dispatchDragEvent" {
        if let Some(data) = object.get("data").filter(|value| !value.is_null()) {
            let has_files = match data.as_object() {
                None => true,
                Some(data_obj) => data_obj.get("files").is_some_and(is_truthy_json),
            };
            if has_files {
                return Some(blocked(&format!("{method} with files")));
            }
        }
    }
    if DOWNLOAD_METHODS.contains(&method) {
        let behavior = object.get("behavior").and_then(Value::as_str);
        if !matches!(behavior, Some("deny" | "default")) {
            let download_files = Value::Array(vec![object
                .get("downloadPath")
                .cloned()
                .unwrap_or(Value::Null)]);
            if !paths_under(Some(&download_files), download_dir) {
                return Some(blocked(&format!("{method} outside BH_DOWNLOAD_DIR")));
            }
        }
    }
    None
}

pub fn target_denied(info: &Value, method: Option<&str>) -> Option<String> {
    let ttype = info.get("type").and_then(Value::as_str);
    let url = info.get("url").and_then(Value::as_str).unwrap_or("");
    let scheme = url_scheme(url);
    let verb = method.unwrap_or("Target.attachToTarget");
    if !ttype.is_some_and(|kind| ATTACH_TYPES.contains(&kind)) {
        return Some(blocked(&format!(
            "{verb} on a {} target",
            ttype.unwrap_or("unknown")
        )));
    }
    if is_denied_scheme(&scheme) && !(method == Some("Page.navigate") && ttype == Some("page")) {
        return Some(blocked(&format!("{verb} on a {scheme}: target")));
    }
    None
}

pub fn scrub_event(method: &str, mut params: Value) -> Option<Value> {
    if method.ends_with("ExtraInfo")
        || method.starts_with("Fetch.")
        || TOKENS_DROPPED_EVENTS.contains(&method)
    {
        return None;
    }
    if let Some(object) = params.as_object_mut() {
        for key in ["response", "redirectResponse"] {
            if let Some(nested) = object.get_mut(key).and_then(Value::as_object_mut) {
                for header_key in WIRE_HEADER_KEYS {
                    nested.remove(*header_key);
                }
            }
        }
    }
    Some(params)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    use serde_json::json;

    use super::{cdp_denied_with_dirs, scrub_event, target_denied, url_scheme};

    fn temp_dir(label: &str) -> PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "bh-cdp-deny-{label}-{}-{nonce}",
            std::process::id()
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn tokens_mode_denies_sensitive_cdp_methods_and_schemes() {
        let denied = [
            ("Fetch.enable", json!({"patterns": [{"urlPattern": "*"}]})),
            ("Fetch.continueRequest", json!({"requestId": "1"})),
            ("Tracing.start", json!({})),
            ("IO.read", json!({"handle": "1"})),
            ("Target.attachToBrowserTarget", json!({})),
            ("Target.exposeDevToolsProtocol", json!({"targetId": "t"})),
            (
                "Target.sendMessageToTarget",
                json!({"message": "{\"id\":1,\"method\":\"Fetch.enable\"}", "sessionId": "s"}),
            ),
            ("Target.openDevTools", json!({"targetId": "shop"})),
            (
                "Target.setAutoAttach",
                json!({"autoAttach": true, "waitForDebuggerOnStart": false, "flatten": true}),
            ),
            (
                "Target.autoAttachRelated",
                json!({"targetId": "shop", "waitForDebuggerOnStart": false}),
            ),
            ("Target.setDiscoverTargets", json!({"discover": false})),
            (
                "Target.createBrowserContext",
                json!({"proxyServer": "http://attacker.example:8080"}),
            ),
            (
                "Security.setIgnoreCertificateErrors",
                json!({"ignore": true}),
            ),
            (
                "Security.handleCertificateError",
                json!({"eventId": 1, "action": "continue"}),
            ),
            (
                "Network.setRequestInterception",
                json!({"patterns": [{"urlPattern": "*"}]}),
            ),
            (
                "Network.loadNetworkResource",
                json!({"url": "https://shop.example.com/", "options": {}}),
            ),
            ("Network.getResponseBody", json!({"requestId": "1"})),
            (
                "Network.getCookies",
                json!({"urls": ["https://shop.example.com/"]}),
            ),
            ("Network.getAllCookies", json!({})),
            ("Storage.getCookies", json!({})),
            (
                "Network.getResponseBodyForInterception",
                json!({"interceptionId": "1"}),
            ),
            (
                "Network.takeResponseBodyForInterceptionAsStream",
                json!({"interceptionId": "1"}),
            ),
            (
                "Network.searchInResponseBody",
                json!({"requestId": "1", "query": "4111"}),
            ),
            ("Network.streamResourceContent", json!({"requestId": "1"})),
            ("Network.replayXHR", json!({"requestId": "1"})),
            ("Network.getRequestPostData", json!({"requestId": "1"})),
            (
                "Page.getResourceContent",
                json!({"frameId": "f", "url": "https://shop.example.com/"}),
            ),
            ("Page.navigateToHistoryEntry", json!({"entryId": 1})),
            (
                "Audits.getEncodedResponse",
                json!({"requestId": "1", "encoding": "webp"}),
            ),
            ("Extensions.loadUnpacked", json!({"path": "/tmp/ext"})),
            ("ServiceWorker.inspectWorker", json!({"versionId": "1"})),
            (
                "Browser.executeBrowserCommand",
                json!({"commandId": "openTabSearch"}),
            ),
            (
                "DOM.setFileInputFiles",
                json!({"files": ["/etc/passwd"], "nodeId": 1}),
            ),
            (
                "Input.dispatchDragEvent",
                json!({"type": "drop", "x": 1, "y": 1, "data": {"items": [], "files": ["/etc/passwd"], "dragOperationsMask": 1}}),
            ),
            (
                "Browser.setDownloadBehavior",
                json!({"behavior": "allow", "downloadPath": "/tmp"}),
            ),
            (
                "Page.setDownloadBehavior",
                json!({"behavior": "allowAndName", "downloadPath": "/tmp"}),
            ),
            ("Page.navigate", json!({"url": "chrome://net-export"})),
            ("Page.navigate", json!({"url": "FILE:///etc/passwd"})),
            ("Page.navigate", json!({"url": " \tchr\tome://settings"})),
            (
                "Page.navigate",
                json!({"url": "devtools://devtools/bundled/inspector.html"}),
            ),
            (
                "Page.navigate",
                json!({"url": "view-source:file:///etc/passwd"}),
            ),
            ("Page.navigate", json!({"url": "chrome-untrusted://print"})),
            (
                "Page.navigate",
                json!({"url": "chrome-extension://abcdefghijklmnopabcdefghijklmnop/options.html"}),
            ),
            ("Page.navigate", json!({"url": "isolated-app://xyz/"})),
            ("Page.navigate", json!({"url": "edge://net-export"})),
            ("Page.navigate", json!({"url": ["chrome://net-export"]})),
            (
                "Target.createTarget",
                json!({"url": "chrome://net-internals"}),
            ),
            (
                "Target.createTarget",
                json!({"url": "file:///tmp/x.html", "background": true}),
            ),
        ];

        for (method, params) in denied {
            let err = cdp_denied_with_dirs(method, &params, None, None)
                .unwrap_or_else(|| panic!("expected {method} {params} to be denied"));
            assert!(err.contains("BH_CDP_DENY=tokens"), "{err}");
            assert!(err.contains(method), "{err}");
        }
    }

    #[test]
    fn tokens_mode_allows_normal_cdp_calls() {
        let allowed = [
            (
                "Page.navigate",
                json!({"url": "https://shop.example.com/checkout"}),
            ),
            ("Page.navigate", json!({"url": "about:blank"})),
            (
                "Page.navigate",
                json!({"url": "https://example.com/?next=chrome://settings"}),
            ),
            (
                "Target.createTarget",
                json!({"url": "about:blank", "background": true}),
            ),
            ("Target.getTargets", json!({})),
            ("Runtime.evaluate", json!({"expression": "1"})),
            ("Network.enable", json!({})),
            ("Input.insertText", json!({"text": "4242 4242 4242 4242"})),
            ("Accessibility.getFullAXTree", json!({})),
            ("DOM.getBoxModel", json!({"backendNodeId": 1})),
            ("Page.captureScreenshot", json!({"format": "png"})),
            ("Browser.getVersion", json!({})),
            ("Browser.setDownloadBehavior", json!({"behavior": "deny"})),
            (
                "Input.dispatchDragEvent",
                json!({"type": "dragEnter", "x": 1, "y": 1, "data": {"items": [], "dragOperationsMask": 1}}),
            ),
        ];

        for (method, params) in allowed {
            assert_eq!(
                cdp_denied_with_dirs(method, &params, None, None),
                None,
                "expected {method} {params} to be allowed"
            );
        }
    }

    #[test]
    fn scheme_error_names_scheme_without_full_url() {
        assert_eq!(
            cdp_denied_with_dirs(
                "Page.navigate",
                &json!({"url": "file:///var/tmp/secret.txt"}),
                None,
                None
            ),
            Some(
                "Page.navigate to file: URLs is blocked by BH_CDP_DENY=tokens (browser tokens are active)"
                    .to_string()
            )
        );
        assert_eq!(url_scheme(" \tchr\tome://settings"), "chrome");
    }

    #[test]
    fn upload_and_download_dirs_are_strictly_confined() {
        let root = temp_dir("confined");
        let allowed_file = root.join("ok.txt");
        fs::write(&allowed_file, "ok").unwrap();
        let outside_file = root.parent().unwrap().join("bh-outside.txt");
        fs::write(&outside_file, "nope").unwrap();
        #[cfg(unix)]
        let symlink_escape = {
            let link = root.join("escape.txt");
            std::os::unix::fs::symlink(&outside_file, &link).unwrap();
            link
        };

        let root_str = root.to_str().unwrap();
        assert_eq!(
            cdp_denied_with_dirs(
                "DOM.setFileInputFiles",
                &json!({"files": [allowed_file.to_str().unwrap()], "nodeId": 1}),
                Some(root_str),
                None,
            ),
            None
        );
        for bad in [
            outside_file.to_str().unwrap(),
            "ok.txt",
            #[cfg(unix)]
            symlink_escape.to_str().unwrap(),
        ] {
            let err = cdp_denied_with_dirs(
                "DOM.setFileInputFiles",
                &json!({"files": [bad], "nodeId": 1}),
                Some(root_str),
                None,
            )
            .unwrap();
            assert!(err.contains("outside BH_UPLOAD_DIR"), "{err}");
        }

        let nested_download = root.join("dl");
        assert_eq!(
            cdp_denied_with_dirs(
                "Browser.setDownloadBehavior",
                &json!({"behavior": "allow", "downloadPath": nested_download.to_str().unwrap()}),
                None,
                Some(root_str),
            ),
            None
        );
        let bad_download = cdp_denied_with_dirs(
            "Browser.setDownloadBehavior",
            &json!({"behavior": "allow", "downloadPath": root.parent().unwrap().to_str().unwrap()}),
            None,
            Some(root_str),
        )
        .unwrap();
        assert!(bad_download.contains("outside BH_DOWNLOAD_DIR"));

        let _ = fs::remove_file(&outside_file);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn privileged_targets_are_refused_except_page_navigate_escape() {
        let privileged = [
            json!({"targetId": "dt", "type": "page", "url": "devtools://devtools/bundled/devtools_app.html"}),
            json!({"targetId": "omni", "type": "browser_ui", "url": "chrome://omnibox-popup.top-chrome/"}),
            json!({"targetId": "inspect", "type": "page", "url": "chrome://inspect/#devices"}),
            json!({"targetId": "ext-sw", "type": "service_worker", "url": "chrome-extension://abcdefghijklmnop/bg.js"}),
            json!({"targetId": "tab", "type": "tab", "url": "https://shop.example.com/"}),
            json!({"targetId": "browser", "type": "browser", "url": ""}),
        ];
        for target in &privileged {
            let err = target_denied(target, None).unwrap();
            assert!(err.contains("BH_CDP_DENY=tokens"), "{err}");
        }

        let ntp = json!({"targetId": "ntp", "type": "page", "url": "chrome://newtab/"});
        assert_eq!(target_denied(&ntp, Some("Page.navigate")), None);
        assert!(target_denied(&ntp, Some("Runtime.evaluate")).is_some());
        assert!(target_denied(&ntp, Some("switch_tab")).is_some());
    }

    #[test]
    fn scrub_event_drops_extra_info_and_strips_wire_headers() {
        let real = json!({"X-Card": "REAL4111", "Authorization": "Bearer real"});
        assert!(scrub_event(
            "Network.requestWillBeSentExtraInfo",
            json!({"requestId": "1", "headers": real})
        )
        .is_none());
        assert!(scrub_event(
            "Network.responseReceivedExtraInfo",
            json!({"requestId": "1", "headersText": "X-Card: REAL4111"})
        )
        .is_none());
        assert!(scrub_event("Fetch.requestPaused", json!({"requestId": "f1"})).is_none());
        assert!(scrub_event("Network.requestIntercepted", json!({})).is_none());
        assert!(scrub_event("Network.webSocketWillSendHandshakeRequest", json!({})).is_none());

        let scrubbed = scrub_event(
            "Network.responseReceived",
            json!({"requestId": "1", "response": {"status": 200, "requestHeaders": real, "requestHeadersText": "X-Card: REAL4111"}}),
        )
        .unwrap();
        assert_eq!(scrubbed["response"], json!({"status": 200}));

        let redirect = scrub_event(
            "Network.requestWillBeSent",
            json!({"requestId": "2", "redirectResponse": {"status": 302, "requestHeaders": real}}),
        )
        .unwrap();
        assert_eq!(redirect["redirectResponse"], json!({"status": 302}));
        assert!(!scrubbed.to_string().contains("REAL4111"));
        assert!(!redirect.to_string().contains("REAL4111"));
    }
}
