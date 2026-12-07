//! HTML escaping for text and attribute contexts.
//!
//! Bidirectional overrides and other controls are removed so a rejected field
//! cannot spoof the form when it is shown again.

pub fn echo_text(input: &str) -> String {
    escape_filtered(input, true)
}

pub fn echo_attr(input: &str) -> String {
    escape_filtered(input, false)
}

fn escape_filtered(input: &str, keep_breaks: bool) -> String {
    let mut out = String::with_capacity(input.len());
    for c in input.chars() {
        if hostile(c) {
            continue;
        }
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            '\n' | '\t' if keep_breaks => out.push(c),
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
    out
}

fn hostile(c: char) -> bool {
    c == '\u{FEFF}'
        || ('\u{202A}'..='\u{202E}').contains(&c)
        || ('\u{2066}'..='\u{2069}').contains(&c)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_markup_and_quotes() {
        assert_eq!(
            echo_text(r#"<script>alert("x")</script> & 'y'"#),
            "&lt;script&gt;alert(&quot;x&quot;)&lt;/script&gt; &amp; &#39;y&#39;"
        );
    }

    #[test]
    fn text_keeps_line_breaks_and_attributes_do_not() {
        assert_eq!(echo_text("a\nb\0c\t"), "a\nbc\t");
        assert_eq!(echo_attr("a\nb\0c\t"), "abc");
    }

    #[test]
    fn strips_bidi_overrides() {
        assert_eq!(echo_attr("in\u{202E}digo"), "indigo");
        assert_eq!(echo_text("a\u{FEFF}b"), "ab");
    }
}
