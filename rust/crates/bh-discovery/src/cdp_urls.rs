//! Derive URLs from a CDP URL without text joins, keeping any `?token=` query intact.

/// Return `url` with `path` appended to its path, preserving any query string,
/// stripping any fragment, and overriding the scheme when `scheme` is `Some`.
pub fn cdp_path(url: &str, path: &str, scheme: Option<&str>) -> String {
    let trimmed = url.trim();
    let before_fragment = trimmed.split('#').next().unwrap_or(trimmed);
    let (before_query, query) = match before_fragment.split_once('?') {
        Some((head, q)) => (head, Some(q)),
        None => (before_fragment, None),
    };

    let mut out = if let Some((orig_scheme, rest)) = before_query.split_once("://") {
        let (authority, orig_path) = match rest.find('/') {
            Some(idx) => (&rest[..idx], &rest[idx..]),
            None => (rest, ""),
        };
        let out_scheme = scheme.unwrap_or(orig_scheme);
        let base_path = orig_path.trim_end_matches('/');
        format!("{out_scheme}://{authority}{base_path}{path}")
    } else {
        let base_path = before_query.trim_end_matches('/');
        match scheme {
            Some(out_scheme) => format!("{out_scheme}:{base_path}{path}"),
            None => format!("{base_path}{path}"),
        }
    };

    if let Some(q) = query.filter(|q| !q.is_empty()) {
        out.push('?');
        out.push_str(q);
    }
    out
}

/// Return `url` with its path replaced by `path`, preserving any query string,
/// stripping any fragment, and overriding the scheme when `scheme` is `Some`.
pub fn cdp_replace_path(url: &str, path: &str, scheme: Option<&str>) -> String {
    let trimmed = url.trim();
    let before_fragment = trimmed.split('#').next().unwrap_or(trimmed);
    let (before_query, query) = match before_fragment.split_once('?') {
        Some((head, q)) => (head, Some(q)),
        None => (before_fragment, None),
    };

    let stripped = if let Some((orig_scheme, rest)) = before_query.split_once("://") {
        let authority = rest.split('/').next().unwrap_or(rest);
        match query.filter(|q| !q.is_empty()) {
            Some(q) => format!("{orig_scheme}://{authority}?{q}"),
            None => format!("{orig_scheme}://{authority}"),
        }
    } else {
        match query.filter(|q| !q.is_empty()) {
            Some(q) => format!("?{q}"),
            None => String::new(),
        }
    };

    cdp_path(&stripped, path, scheme)
}

/// Log and error label containing only endpoint topology, never CDP credentials,
/// session paths, query tokens, or per-session cloud subdomains.
pub fn safe_connection_label(url: &str) -> String {
    let trimmed = url.trim();
    let Some((scheme, rest)) = trimmed.split_once("://") else {
        return "<redacted-cdp-endpoint>".to_string();
    };
    if !is_valid_scheme(scheme) {
        return "<redacted-cdp-endpoint>".to_string();
    }
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let host_port = authority.rsplit('@').next().unwrap_or_default();
    if host_port.is_empty() {
        return "<redacted-cdp-endpoint>".to_string();
    }

    let (host, port) = if let Some(after_bracket) = host_port.strip_prefix('[') {
        let Some((ipv6_host, tail)) = after_bracket.split_once(']') else {
            return "<redacted-cdp-endpoint>".to_string();
        };
        if ipv6_host.is_empty() {
            return "<redacted-cdp-endpoint>".to_string();
        }
        let port = if tail.is_empty() {
            None
        } else {
            let Some(port_str) = tail.strip_prefix(':') else {
                return "<redacted-cdp-endpoint>".to_string();
            };
            let Ok(parsed_port) = port_str.parse::<u16>() else {
                return "<redacted-cdp-endpoint>".to_string();
            };
            Some(parsed_port)
        };
        (ipv6_host.to_ascii_lowercase(), port)
    } else if let Some((raw_host, port_str)) = host_port.rsplit_once(':') {
        if raw_host.is_empty() {
            return "<redacted-cdp-endpoint>".to_string();
        }
        let Ok(parsed_port) = port_str.parse::<u16>() else {
            return "<redacted-cdp-endpoint>".to_string();
        };
        (raw_host.to_ascii_lowercase(), Some(parsed_port))
    } else {
        (host_port.to_ascii_lowercase(), None)
    };

    if host.is_empty() {
        return "<redacted-cdp-endpoint>".to_string();
    }

    let formatted_host = if host.contains(':') {
        format!("[{host}]")
    } else if !is_ipv4_literal(&host) && host.matches('.').count() > 1 {
        let parts: Vec<&str> = host.split('.').collect();
        let len = parts.len();
        format!("*.{}.{}", parts[len - 2], parts[len - 1])
    } else {
        host
    };

    let scheme_lower = scheme.to_ascii_lowercase();
    match port {
        Some(port) => format!("{scheme_lower}://{formatted_host}:{port}"),
        None => format!("{scheme_lower}://{formatted_host}"),
    }
}

fn is_valid_scheme(scheme: &str) -> bool {
    let mut chars = scheme.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    first.is_ascii_alphabetic()
        && chars.all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '+' | '-' | '.'))
}

fn is_ipv4_literal(host: &str) -> bool {
    !host.is_empty() && host.chars().all(|ch| ch.is_ascii_digit() || ch == '.')
}

#[cfg(test)]
mod tests {
    use super::{cdp_path, cdp_replace_path, safe_connection_label};

    #[test]
    fn cdp_path_preserves_token_query_and_strips_fragment() {
        assert_eq!(
            cdp_path("https://b.example.test?token=abc", "/json/version", None),
            "https://b.example.test/json/version?token=abc"
        );
        assert_eq!(
            cdp_path(
                "https://b.example.test/?token=abc#frag",
                "/json/version",
                None
            ),
            "https://b.example.test/json/version?token=abc"
        );
        assert_eq!(
            cdp_path("http://[::1]:9333/proxy/?token=abc", "/json/version", None),
            "http://[::1]:9333/proxy/json/version?token=abc"
        );
        assert_eq!(
            cdp_path("http://127.0.0.1:9333", "/json/version", None),
            "http://127.0.0.1:9333/json/version"
        );
    }

    #[test]
    fn cdp_replace_path_switches_scheme_and_keeps_query() {
        assert_eq!(
            cdp_replace_path(
                "http://[::1]:9333/?token=abc",
                "/devtools/browser/id",
                Some("ws")
            ),
            "ws://[::1]:9333/devtools/browser/id?token=abc"
        );
        assert_eq!(
            cdp_replace_path(
                "http://127.0.0.1:9333/json/version?token=abc",
                "/devtools/browser/id",
                Some("ws")
            ),
            "ws://127.0.0.1:9333/devtools/browser/id?token=abc"
        );
    }

    #[test]
    fn safe_connection_label_scrubs_credentials_paths_queries_and_subdomains() {
        assert_eq!(
            safe_connection_label("https://b.session.example.test?token=SECRET"),
            "https://*.example.test"
        );
        assert_eq!(
            safe_connection_label("wss://user:secret@example.com/session/token?x=1"),
            "wss://example.com"
        );
        assert_eq!(
            safe_connection_label("http://127.0.0.1:9333/json/version?token=SECRET"),
            "http://127.0.0.1:9333"
        );
        assert_eq!(
            safe_connection_label("http://[::1]:9333/?token=SECRET"),
            "http://[::1]:9333"
        );
        assert_eq!(
            safe_connection_label("b.session.example.test?token=SECRET"),
            "<redacted-cdp-endpoint>"
        );
    }
}
