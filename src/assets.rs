//! Same-origin files compiled into the binary.
//!
//! Paths are allow-listed after one percent-decode. Nothing outside this list
//! can be read, including the repository and the process environment.

pub struct Asset {
    pub content_type: &'static str,
    pub body: &'static [u8],
}

const CSS: &str = "text/css; charset=utf-8";
const JS: &str = "text/javascript; charset=utf-8";
const PNG: &str = "image/png";
const ICO: &str = "image/x-icon";
const WOFF2: &str = "font/woff2";

pub fn site_js() -> &'static str {
    include_str!("../assets/site.js")
}

pub fn site_css() -> &'static str {
    include_str!("../assets/site.css")
}

pub fn design_tokens_css() -> &'static str {
    include_str!("styles/design-tokens.css")
}

pub fn project_tokens_css() -> &'static str {
    include_str!("styles/project-tokens.css")
}

pub fn fonts_css() -> &'static str {
    include_str!("styles/fonts.css")
}

pub fn find_asset(request_path: &str) -> Option<Asset> {
    let path = normalize_path(request_path)?;
    let (content_type, body) = match path.as_str() {
        "/site.js" => (JS, site_js().as_bytes()),
        "/styles/site.css" => (CSS, site_css().as_bytes()),
        "/styles/design-tokens.css" => (CSS, design_tokens_css().as_bytes()),
        "/styles/project-tokens.css" => (CSS, project_tokens_css().as_bytes()),
        "/styles/fonts.css" => (CSS, fonts_css().as_bytes()),
        "/favicon.ico" => (ICO, include_bytes!("../public/favicon.ico").as_slice()),
        "/indigo-bailey-portrait.PNG" => (
            PNG,
            include_bytes!("../public/indigo-bailey-portrait.PNG").as_slice(),
        ),
        "/fonts/Stolzl-Thin.woff2" => (
            WOFF2,
            include_bytes!("../public/fonts/Stolzl-Thin.woff2").as_slice(),
        ),
        "/fonts/Stolzl-Light.woff2" => (
            WOFF2,
            include_bytes!("../public/fonts/Stolzl-Light.woff2").as_slice(),
        ),
        "/fonts/Stolzl-Book.woff2" => (
            WOFF2,
            include_bytes!("../public/fonts/Stolzl-Book.woff2").as_slice(),
        ),
        "/fonts/Stolzl-Regular.woff2" => (
            WOFF2,
            include_bytes!("../public/fonts/Stolzl-Regular.woff2").as_slice(),
        ),
        "/fonts/Stolzl-Medium.woff2" => (
            WOFF2,
            include_bytes!("../public/fonts/Stolzl-Medium.woff2").as_slice(),
        ),
        "/fonts/Stolzl-Bold.woff2" => (
            WOFF2,
            include_bytes!("../public/fonts/Stolzl-Bold.woff2").as_slice(),
        ),
        "/fonts/neue-kabel.woff2" => (
            WOFF2,
            include_bytes!("../public/fonts/neue-kabel.woff2").as_slice(),
        ),
        "/fonts/New Order Regular.woff2" => (
            WOFF2,
            include_bytes!("../public/fonts/New Order Regular.woff2").as_slice(),
        ),
        _ => return None,
    };
    Some(Asset { content_type, body })
}

/// Decode a request path once and reject traversal, NUL, and controls.
pub fn normalize_path(request_path: &str) -> Option<String> {
    if request_path.len() > 512 || !request_path.starts_with('/') {
        return None;
    }
    let decoded = percent_decode(request_path)?;
    if decoded.contains('\\') || decoded.contains('\0') {
        return None;
    }
    let mut parts = Vec::new();
    for segment in decoded.split('/') {
        if segment.is_empty() || segment == "." {
            continue;
        }
        if segment == ".." || segment.contains('\\') {
            return None;
        }
        parts.push(segment);
    }
    Some(format!("/{}", parts.join("/")))
}

fn percent_decode(input: &str) -> Option<String> {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'%' => {
                if index + 2 >= bytes.len() {
                    return None;
                }
                let high = from_hex(bytes[index + 1])?;
                let low = from_hex(bytes[index + 2])?;
                let byte = (high << 4) | low;
                if byte == 0 {
                    return None;
                }
                out.push(byte);
                index += 3;
            }
            byte if byte < 0x20 || byte == 0x7f => return None,
            byte => {
                out.push(byte);
                index += 1;
            }
        }
    }
    String::from_utf8(out).ok()
}

fn from_hex(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_traversal() {
        assert!(normalize_path("/fonts/../Cargo.toml").is_none());
        assert!(normalize_path("/fonts/%2e%2e/Cargo.toml").is_none());
        assert!(normalize_path("/fonts/%2e%2e%2fCargo.toml").is_none());
        assert!(normalize_path("/%00").is_none());
        assert!(normalize_path("/fonts/%252e%252e/secret").is_some());
        assert!(find_asset("/fonts/%252e%252e/secret").is_none());
        assert!(find_asset("/../src/main.rs").is_none());
        assert!(find_asset("/fonts/..%2f..%2fCargo.toml").is_none());
    }

    #[test]
    fn decodes_the_spaced_font_name() {
        let asset = find_asset("/fonts/New%20Order%20Regular.woff2").expect("font");
        assert!(asset.body.starts_with(b"wOF2"));
    }

    #[test]
    fn portrait_and_tokens_are_present() {
        let portrait = find_asset("/indigo-bailey-portrait.PNG").expect("portrait");
        assert!(portrait.body.starts_with(b"\x89PNG"));
        let tokens = find_asset("/styles/design-tokens.css").expect("tokens");
        let css = std::str::from_utf8(tokens.body).unwrap();
        assert!(css.contains("--space-xs:  4px;"));
        assert!(css.contains("--space-sm:  7px;"));
        assert!(css.contains("--space-md:  11px;"));
        assert!(css.contains("--space-lg:  18px;"));
        assert!(css.contains("--space-xl:  29px;"));
        assert!(css.contains("--space-2xl: 47px;"));
        assert!(css.contains("--space-3xl: 76px;"));
        assert!(css.contains("--space-4xl: 123px;"));
        assert!(css.contains("--space-5xl: 199px;"));
        assert!(css.contains("--text-xl:   1.618rem;"));
        assert!(css.contains("1.618033988749"));
    }

    #[test]
    fn project_palette_has_seven_groups_and_no_pure_extremes() {
        let css = project_tokens_css();
        for token in [
            "--primary:",
            "--primary-dark:",
            "--secondary:",
            "--secondary-dark:",
            "--accent:",
            "--signature:",
            "--signature-dark:",
            "--signature-deep:",
            "--warm:",
            "--warm-dark:",
            "--dark-canvas:",
            "--dark-surface:",
            "--dark-border:",
            "--light-primary:",
            "--light-muted:",
        ] {
            assert!(css.contains(token), "{token}");
        }
        let lower = css.to_ascii_lowercase();
        assert!(!lower.contains("#fff"));
        assert!(!lower.contains("#ffffff"));
        assert!(!lower.contains("#000"));
        assert!(!lower.contains("#000000"));
    }

    #[test]
    fn script_does_not_build_html_from_strings() {
        let js = site_js();
        assert!(js.contains("data-scroll-threshold"));
        assert!(js.contains("scrollY > threshold"));
        assert!(!js.contains("innerHTML"));
        assert!(!js.contains("eval("));
        assert!(!js.contains("document.write"));
        assert!(!js.contains("60"));
        assert!(site_css().contains(&format!("max-width: {}px", crate::nav::MOBILE_MAX_PX)));
    }
}
