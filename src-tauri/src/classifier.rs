use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::LazyLock;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ClassificationResult {
    pub category: String,
    pub tags: Vec<String>,
    pub is_secret: bool,
    pub color_value: Option<String>,
}

static EMAIL_EXACT_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^[a-z0-9._%+\-]+@[a-z0-9.\-]+\.[a-z]{2,}$").unwrap());

static EMAIL_INLINE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\b[a-z0-9._%+\-]+@[a-z0-9.\-]+\.[a-z]{2,}\b").unwrap());

static URL_EXACT_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^https?://[^\s/$.?#].[^\s]*$").unwrap());

static URL_DOMAIN_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^https?://(?:www\.)?([^/:?#\s]+)").unwrap());

static HEX_COLOR_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^#(?:[0-9a-fA-F]{3}|[0-9a-fA-F]{4}|[0-9a-fA-F]{6}|[0-9a-fA-F]{8})$").unwrap()
});

static RGB_COLOR_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)^rgba?\(\s*\d{1,3}\s*,\s*\d{1,3}\s*,\s*\d{1,3}(?:\s*,\s*(?:0|1|0?\.\d+))?\s*\)$",
    )
    .unwrap()
});

static SECRET_PATTERNS: LazyLock<Vec<(&'static str, Regex)>> = LazyLock::new(|| {
    vec![
        ("aws-key", Regex::new(r"\bAKIA[0-9A-Z]{16}\b").unwrap()),
        (
            "github-token",
            Regex::new(r"\bgh[pousr]_[A-Za-z0-9_]{36,}\b").unwrap(),
        ),
        (
            "api-key",
            Regex::new(r"\bsk-[A-Za-z0-9_\-]{20,}\b").unwrap(),
        ),
        (
            "stripe-key",
            Regex::new(r"\b(?:sk|pk)_(?:live|test)_[0-9a-zA-Z]{24,}\b").unwrap(),
        ),
        (
            "jwt",
            Regex::new(r"\beyJ[A-Za-z0-9_\-]+\.eyJ[A-Za-z0-9_\-]+\.[A-Za-z0-9_\-]+\b").unwrap(),
        ),
        (
            "private-key",
            Regex::new(r"-----BEGIN (?:RSA |EC |OPENSSH |PGP )?PRIVATE KEY-----").unwrap(),
        ),
        (
            "env-secret",
            Regex::new(
                r"(?im)^[A-Z0-9_]*(?:SECRET|TOKEN|PASSWORD|API_KEY|PRIVATE_KEY)\s*=\s*\S{8,}",
            )
            .unwrap(),
        ),
    ]
});

static CODE_PATTERNS: LazyLock<Vec<(&'static str, Regex)>> = LazyLock::new(|| {
    vec![
        ("expressions", Regex::new(r#"(?m)(?:\bconsole\.(?:log|warn|error)\s*\(|\bprint\s*\(|^\s*#include\s*[<"]|\b(?:int|void)\s+main\s*\(|^\s*\$[A-Za-z_]\w*\s*=)"#).unwrap()),
        ("rust", Regex::new(r"(?m)\b(?:fn\s+\w+\s*\(|pub\s+(?:fn|struct|enum|mod)\b|let\s+mut\b|impl\s+\w+)").unwrap()),
        ("js-ts", Regex::new(r"(?m)\b(?:function\s+\w+\s*\(|(?:const|let)\s+\w+\s*=|import\s+.*\s+from\s+|export\s+(?:default|const|function|interface|type)\b|=>\s*\{)").unwrap()),
        ("python", Regex::new(r"(?m)\b(?:def\s+\w+\s*\(.*\):|class\s+\w+(?:\(.*\))?:|from\s+\w+\s+import\b)").unwrap()),
        ("sql", Regex::new(r"(?im)\b(?:SELECT\s+.+\s+FROM|INSERT\s+INTO|UPDATE\s+\w+\s+SET|CREATE\s+TABLE)\b").unwrap()),
        ("html-xml", Regex::new(r"(?s)<[a-zA-Z][a-zA-Z0-9\-]*(?:\s+[^>]*)?>.*</[a-zA-Z][a-zA-Z0-9\-]*>").unwrap()),
        ("json", Regex::new(r#"^\s*[\{\[]\s*"[^"]+"\s*:"#).unwrap()),
        ("shell", Regex::new(r"(?m)^(?:\$\s+|cargo\s+|npm\s+|git\s+|docker\s+|kubectl\s+)").unwrap()),
    ]
});

/// Computes Shannon entropy in bits per character.
pub fn shannon_entropy(s: &str) -> f64 {
    if s.is_empty() {
        return 0.0;
    }
    let mut counts: HashMap<char, usize> = HashMap::new();
    let mut len = 0usize;
    for ch in s.chars() {
        *counts.entry(ch).or_insert(0) += 1;
        len += 1;
    }
    let total = len as f64;
    counts.values().fold(0.0, |acc, &c| {
        let p = (c as f64) / total;
        acc - p * p.log2()
    })
}

/// Detects random/high-entropy password strings using mixed character-class heuristics.
pub fn looks_like_password(trimmed: &str) -> bool {
    if trimmed.len() < 8 || trimmed.len() > 256 {
        return false;
    }
    if trimmed.chars().any(char::is_whitespace) {
        return false;
    }
    if URL_EXACT_RE.is_match(trimmed)
        || EMAIL_EXACT_RE.is_match(trimmed)
        || HEX_COLOR_RE.is_match(trimmed)
    {
        return false;
    }
    // Avoid flagging Windows/Unix file paths as passwords
    if trimmed.contains(":\\") || trimmed.starts_with('/') {
        return false;
    }

    let has_upper = trimmed.chars().any(|c| c.is_ascii_uppercase());
    let has_lower = trimmed.chars().any(|c| c.is_ascii_lowercase());
    let has_digit = trimmed.chars().any(|c| c.is_ascii_digit());
    let has_symbol = trimmed.chars().any(|c| !c.is_ascii_alphanumeric());

    let classes = [has_upper, has_lower, has_digit, has_symbol]
        .into_iter()
        .filter(|&b| b)
        .count();

    let entropy = shannon_entropy(trimmed);

    (classes >= 3 && entropy >= 2.75) || (trimmed.len() >= 12 && classes >= 2 && entropy >= 3.35)
}

pub fn classify(content: &str) -> ClassificationResult {
    classify_with_hint(content, false)
}

pub fn classify_with_hint(content: &str, privacy_hint: bool) -> ClassificationResult {
    let trimmed = content.trim();
    let mut tags: Vec<String> = Vec::new();

    // 6. Check Code patterns
    for (lang_tag, re) in CODE_PATTERNS.iter() {
        if re.is_match(trimmed) {
            tags.push("code".to_string());
            tags.push((*lang_tag).to_string());
            return ClassificationResult {
                category: "code".to_string(),
                tags,
                is_secret: false,
                color_value: None,
            };
        }
    }

    // 0. Windows clipboard privacy hint (e.g., password manager excluded content)
    if privacy_hint {
        tags.push("secret".to_string());
        tags.push("password-manager".to_string());
        return ClassificationResult {
            category: "secret".to_string(),
            tags,
            is_secret: true,
            color_value: None,
        };
    }

    // 1. Check explicit secret/API key regexes
    for (tag, re) in SECRET_PATTERNS.iter() {
        if re.is_match(trimmed) {
            tags.push("secret".to_string());
            tags.push((*tag).to_string());
            return ClassificationResult {
                category: "secret".to_string(),
                tags,
                is_secret: true,
                color_value: None,
            };
        }
    }

    // 2. Check Color Hex / RGB swatches
    if HEX_COLOR_RE.is_match(trimmed) || RGB_COLOR_RE.is_match(trimmed) {
        tags.push("color".to_string());
        return ClassificationResult {
            category: "color".to_string(),
            tags,
            is_secret: false,
            color_value: Some(trimmed.to_string()),
        };
    }

    // 3. Check exact email
    if EMAIL_EXACT_RE.is_match(trimmed) {
        tags.push("email".to_string());
        if let Some(domain) = trimmed.split('@').nth(1) {
            tags.push(domain.to_lowercase());
        }
        return ClassificationResult {
            category: "email".to_string(),
            tags,
            is_secret: false,
            color_value: None,
        };
    }

    // 4. Check URL
    if URL_EXACT_RE.is_match(trimmed) {
        tags.push("url".to_string());
        if let Some(caps) = URL_DOMAIN_RE.captures(trimmed) {
            if let Some(domain) = caps.get(1) {
                tags.push(domain.as_str().to_lowercase());
            }
        }
        return ClassificationResult {
            category: "url".to_string(),
            tags,
            is_secret: false,
            color_value: None,
        };
    }

    // 5. Check Shannon entropy + mixed character heuristics for passwords
    if looks_like_password(trimmed) {
        tags.push("secret".to_string());
        tags.push("password".to_string());
        return ClassificationResult {
            category: "secret".to_string(),
            tags,
            is_secret: true,
            color_value: None,
        };
    }

    // 7. Fallback inline email
    if !trimmed.contains('\n') && trimmed.len() < 120 && EMAIL_INLINE_RE.is_match(trimmed) {
        tags.push("email".to_string());
        return ClassificationResult {
            category: "email".to_string(),
            tags,
            is_secret: false,
            color_value: None,
        };
    }

    tags.push("text".to_string());
    ClassificationResult {
        category: "text".to_string(),
        tags,
        is_secret: false,
        color_value: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_classify_email() {
        let res = classify("alex.morgan@example.com");
        assert_eq!(res.category, "email");
        assert!(!res.is_secret);
    }

    #[test]
    fn test_classify_url() {
        let res = classify("https://tauri.app/v2/guides/");
        assert_eq!(res.category, "url");
        assert!(res.tags.contains(&"tauri.app".to_string()));
    }

    #[test]
    fn test_classify_code() {
        let res = classify("pub fn hello(name: &str) -> String { format!(\"Hi {}\", name) }");
        assert_eq!(res.category, "code");
        assert!(res.tags.contains(&"rust".to_string()));
    }

    #[test]
    fn test_classify_secret() {
        let res = classify("AKIAIOSFODNN7EXAMPLE");
        assert_eq!(res.category, "secret");
        assert!(res.is_secret);
    }

    #[test]
    fn test_classify_entropy_password() {
        let res = classify("Tr0ub4dor&3#xQ9!");
        assert_eq!(res.category, "secret");
        assert!(res.is_secret);
        assert!(res.tags.contains(&"password".to_string()));
    }

    #[test]
    fn test_classify_color_swatch() {
        let hex = classify("#0F1117");
        assert_eq!(hex.category, "color");
        assert_eq!(hex.color_value.as_deref(), Some("#0F1117"));

        let rgb = classify("rgb(99, 102, 241)");
        assert_eq!(rgb.category, "color");
        assert_eq!(rgb.color_value.as_deref(), Some("rgb(99, 102, 241)"));
    }

    #[test]
    fn test_classify_privacy_hint() {
        let res = classify_with_hint("hunter2", true);
        assert_eq!(res.category, "secret");
        assert!(res.is_secret);
    }
}

pub fn clean_link(input: &str) -> String {
    let keep = || input.to_owned();
    if input.chars().any(char::is_whitespace)
        || !input.get(..8.min(input.len())).is_some_and(|s| {
            s.to_ascii_lowercase().starts_with("http://") || s.eq_ignore_ascii_case("https://")
        })
    {
        return keep();
    }
    let (url, fragment) = input.split_at(input.find('#').unwrap_or(input.len()));
    let Some((base, query)) = url.split_once('?') else {
        return keep();
    };
    let mut kept = Vec::new();
    for part in query.split('&') {
        let key = part.split('=').next().unwrap_or("").to_ascii_lowercase();
        if matches!(
            key.as_str(),
            "sig" | "signature" | "x-amz-signature" | "x-goog-signature"
        ) {
            return keep();
        }
        if !key.starts_with("utm_") && !matches!(key.as_str(), "utm" | "si" | "fbclid" | "gclid") {
            kept.push(part)
        }
    }
    if kept.is_empty() {
        format!("{base}{fragment}")
    } else {
        format!("{base}?{}{fragment}", kept.join("&"))
    }
}

#[test]
fn clean_links_preserve_payloads() {
    assert_eq!(
        clean_link("https://a.b/?utm=x&v=a%20b&si=1&utm_medium=mail#top"),
        "https://a.b/?v=a%20b#top"
    );
    for s in [
        "text ?si=1",
        "https://a.b/?sig=x&si=y",
        "https://a.b/#?si=x",
    ] {
        assert_eq!(clean_link(s), s);
    }
}
