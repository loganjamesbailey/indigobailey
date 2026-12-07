//! Server-rendered document. Field values are escaped; notices are fixed strings.

use crate::contact::{
    ContactIssue, ACCEPTED_NOTICE, CONTACT_EXPIRED, CONTACT_LIMITED, EMAIL_MAX, MESSAGE_MAX,
    NAME_MAX,
};
use crate::content::{
    ABOUT_PARAGRAPHS, ABOUT_STATS, CONTACT_EMAIL, DESCRIPTION, NAV_LINKS, SITE_NAME, SITE_URL,
    TITLE, WORKS,
};
use crate::escape::{echo_attr, echo_text};
use crate::nav::{is_scrolled, menu_locks_scroll, MOBILE_MAX_PX, SCROLL_ELEVATION_PX};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Banner {
    None,
    Accepted,
    Invalid,
    Expired,
    Limited,
}

pub struct PageView<'a> {
    pub year: i32,
    pub csrf_token: &'a str,
    pub name: &'a str,
    pub email: &'a str,
    pub message: &'a str,
    pub issues: &'a [ContactIssue],
    pub banner: Banner,
}

pub fn render_page(page: &PageView<'_>) -> String {
    let (name, email, message, issues) = match page.banner {
        Banner::Invalid => (page.name, page.email, page.message, page.issues),
        Banner::None | Banner::Accepted | Banner::Expired | Banner::Limited => {
            ("", "", "", &[][..])
        }
    };

    let mut html = String::with_capacity(24 * 1024);
    html.push_str("<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n");
    html.push_str("<meta charset=\"utf-8\">\n");
    html.push_str("<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n");
    push_title(&mut html);
    meta_name(&mut html, "description", DESCRIPTION);
    html.push_str("<link rel=\"canonical\" href=\"");
    html.push_str(&echo_attr(SITE_URL));
    html.push_str("\">\n");
    meta_prop(&mut html, "og:title", TITLE);
    meta_prop(&mut html, "og:description", DESCRIPTION);
    meta_prop(&mut html, "og:url", SITE_URL);
    meta_prop(&mut html, "og:site_name", SITE_NAME);
    meta_prop(&mut html, "og:locale", "en_US");
    meta_prop(&mut html, "og:type", "website");
    html.push_str("<link rel=\"icon\" href=\"/favicon.ico\">\n");
    html.push_str("<link rel=\"stylesheet\" href=\"/styles/fonts.css\">\n");
    html.push_str("<link rel=\"stylesheet\" href=\"/styles/design-tokens.css\">\n");
    html.push_str("<link rel=\"stylesheet\" href=\"/styles/project-tokens.css\">\n");
    html.push_str("<link rel=\"stylesheet\" href=\"/styles/site.css\">\n");
    html.push_str("</head>\n<body>\n");
    html.push_str("<a class=\"skip-link\" href=\"#main\">Skip to content</a>\n");
    render_nav(&mut html);
    html.push_str("<main id=\"main\" tabindex=\"-1\">\n");
    render_hero(&mut html);
    render_about(&mut html);
    render_work(&mut html);
    render_contact(
        &mut html,
        page.csrf_token,
        name,
        email,
        message,
        issues,
        page.banner,
    );
    html.push_str("</main>\n");
    render_footer(&mut html, page.year);
    html.push_str("<script src=\"/site.js\" defer></script>\n");
    html.push_str("</body>\n</html>\n");
    html
}

pub fn render_notice_page(message: &str) -> String {
    let mut html = String::new();
    html.push_str("<!DOCTYPE html>\n<html lang=\"en\"><head><meta charset=\"utf-8\">");
    push_title(&mut html);
    html.push_str("<link rel=\"stylesheet\" href=\"/styles/project-tokens.css\">");
    html.push_str("<link rel=\"stylesheet\" href=\"/styles/site.css\">");
    html.push_str("</head><body><main class=\"notice-page\"><p>");
    html.push_str(&echo_text(message));
    html.push_str("</p><p><a href=\"/\">Indigo Bailey</a></p></main></body></html>");
    html
}

fn push_title(html: &mut String) {
    html.push_str("<title>");
    html.push_str(&echo_text(TITLE));
    html.push_str("</title>\n");
}

fn meta_name(html: &mut String, name: &str, content: &str) {
    html.push_str("<meta name=\"");
    html.push_str(&echo_attr(name));
    html.push_str("\" content=\"");
    html.push_str(&echo_attr(content));
    html.push_str("\">\n");
}

fn meta_prop(html: &mut String, property: &str, content: &str) {
    html.push_str("<meta property=\"");
    html.push_str(&echo_attr(property));
    html.push_str("\" content=\"");
    html.push_str(&echo_attr(content));
    html.push_str("\">\n");
}

fn render_nav(html: &mut String) {
    let scrolled = if is_scrolled(0) { " is-scrolled" } else { "" };
    html.push_str("<nav class=\"nav");
    html.push_str(scrolled);
    html.push_str("\" data-nav data-scroll-threshold=\"");
    html.push_str(&SCROLL_ELEVATION_PX.to_string());
    html.push_str("\" data-mobile-max=\"");
    html.push_str(&MOBILE_MAX_PX.to_string());
    html.push_str("\" aria-label=\"Primary\">\n");
    html.push_str("<a class=\"logo\" href=\"#\">Indigo Bailey</a>\n");
    html.push_str("<div class=\"nav-desktop\">\n");
    for link in NAV_LINKS {
        html.push_str("<a class=\"nav-link\" href=\"");
        html.push_str(&echo_attr(link.href));
        html.push_str("\">");
        html.push_str(&echo_text(link.label));
        html.push_str("</a>\n");
    }
    html.push_str("</div>\n");
    html.push_str("<button class=\"nav-toggle\" type=\"button\" data-nav-toggle aria-label=\"Toggle navigation\" aria-expanded=\"false\" aria-controls=\"nav-menu\">");
    html.push_str("<svg class=\"icon-open\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.5\" aria-hidden=\"true\"><path d=\"M3 7h18M3 12h12M3 17h18\"/></svg>");
    html.push_str("<svg class=\"icon-close\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.5\" aria-hidden=\"true\"><path d=\"M6 6l12 12M6 18L18 6\"/></svg>");
    html.push_str("</button>\n");
    html.push_str("<div class=\"nav-mobile-menu\" id=\"nav-menu\" data-nav-menu");
    if !menu_locks_scroll(false) {
        html.push_str(" hidden");
    }
    html.push_str(">\n");
    for link in NAV_LINKS {
        html.push_str("<a href=\"");
        html.push_str(&echo_attr(link.href));
        html.push_str("\">");
        html.push_str(&echo_text(link.label));
        html.push_str("</a>\n");
    }
    html.push_str("</div>\n</nav>\n");
}

fn render_hero(html: &mut String) {
    html.push_str("<section id=\"hero\" class=\"hero\">\n");
    html.push_str("<div class=\"hero-wash\" aria-hidden=\"true\"></div>\n");
    html.push_str("<div class=\"hero-golden-line\" aria-hidden=\"true\"></div>\n");
    html.push_str("<div class=\"hero-copy\">\n");
    html.push_str("<p class=\"eyebrow\">Writer · Creative · Storyteller</p>\n");
    html.push_str("<div class=\"hero-name-row\">\n");
    html.push_str("<h1>Indigo<br><span>Bailey</span></h1>\n");
    html.push_str("<div class=\"portrait\"><img src=\"/indigo-bailey-portrait.PNG\" alt=\"Indigo Bailey\" width=\"1792\" height=\"2400\"></div>\n");
    html.push_str("</div>\n");
    html.push_str("<p class=\"hero-subtitle\">Crafting stories that illuminate the spaces between what is said and what is felt.</p>\n");
    html.push_str("<div class=\"hero-actions\">\n");
    html.push_str("<a class=\"btn btn-primary\" href=\"#work\">View Work</a>\n");
    html.push_str("<a class=\"btn btn-secondary\" href=\"#about\">About Me</a>\n");
    html.push_str("</div>\n</div>\n");
    html.push_str("<div class=\"hero-fade\" aria-hidden=\"true\"></div>\n");
    html.push_str("<div class=\"hero-transition-shimmer\" aria-hidden=\"true\"></div>\n");
    html.push_str("<div class=\"hero-scroll-indicator\" aria-hidden=\"true\"><span>Scroll</span><i></i></div>\n");
    html.push_str("</section>\n");
}

fn render_about(html: &mut String) {
    html.push_str("<section id=\"about\" class=\"band\">\n");
    html.push_str("<p class=\"eyebrow\">01 — About</p>\n");
    html.push_str("<div class=\"layout-golden about-grid\">\n<div>\n");
    html.push_str("<h2>Words are the architecture<br><span>of feeling.</span></h2>\n");
    html.push_str("<div class=\"prose\">\n");
    for paragraph in ABOUT_PARAGRAPHS {
        html.push_str("<p>");
        html.push_str(&echo_text(paragraph));
        html.push_str("</p>\n");
    }
    html.push_str("</div>\n</div>\n<div class=\"stack-offset\">\n");
    for stat in ABOUT_STATS {
        html.push_str("<div class=\"stat ");
        html.push_str(stat.rule);
        html.push_str("\"><p class=\"eyebrow\">");
        html.push_str(&echo_text(stat.label));
        html.push_str("</p><p>");
        html.push_str(&echo_text(stat.value));
        html.push_str("</p></div>\n");
    }
    html.push_str("</div>\n</div>\n</section>\n");
}

fn render_work(html: &mut String) {
    html.push_str("<section id=\"work\" class=\"band band-canvas\">\n");
    html.push_str("<p class=\"eyebrow\">02 — Work</p>\n");
    html.push_str("<h2>Selected Writing</h2>\n");
    html.push_str("<p class=\"lede\">A curated selection of creative work spanning fiction, poetry, and personal essay.</p>\n");
    html.push_str("<div class=\"work-grid\">\n");
    for work in WORKS {
        html.push_str("<article id=\"");
        html.push_str(&echo_attr(work.slug));
        html.push_str("\" class=\"work-card\">\n");
        html.push_str("<div class=\"work-stripe ");
        html.push_str(work.accent.class());
        html.push_str("\" aria-hidden=\"true\"></div>\n");
        html.push_str("<p class=\"eyebrow\">");
        html.push_str(&echo_text(work.category));
        html.push_str("</p>\n<h3>");
        html.push_str(&echo_text(work.title));
        html.push_str("</h3>\n<p>");
        html.push_str(&echo_text(work.description));
        html.push_str("</p>\n<p class=\"more\"><span>Read More</span><span aria-hidden=\"true\">→</span></p>\n");
        html.push_str("</article>\n");
    }
    html.push_str("</div>\n</section>\n");
}

fn render_contact(
    html: &mut String,
    csrf: &str,
    name: &str,
    email: &str,
    message: &str,
    issues: &[ContactIssue],
    banner: Banner,
) {
    html.push_str("<section id=\"contact\" class=\"band\">\n");
    html.push_str("<div class=\"section-rule\" aria-hidden=\"true\"></div>\n");
    html.push_str("<p class=\"eyebrow\">03 — Contact</p>\n");
    html.push_str("<div class=\"layout-golden contact-grid\">\n<div>\n");
    html.push_str("<h2>Get in Touch</h2>\n");
    html.push_str("<p class=\"lede contact-lede\">For collaborations, inquiries, or just to say hello — I'd love to hear from you.</p>\n");
    render_banner(html, banner, issues);
    html.push_str("<form class=\"contact-form\" method=\"post\" action=\"/contact\" accept-charset=\"utf-8\">\n");
    html.push_str("<input type=\"hidden\" name=\"csrf\" value=\"");
    html.push_str(&echo_attr(csrf));
    html.push_str("\" autocomplete=\"off\">\n");
    text_field(
        html,
        "text",
        "name",
        "Your name",
        "Your Name",
        name,
        NAME_MAX,
        "name",
    );
    text_field(
        html,
        "email",
        "email",
        "Email address",
        "Email Address",
        email,
        EMAIL_MAX,
        "email",
    );
    html.push_str("<textarea class=\"field\" name=\"message\" rows=\"5\" required maxlength=\"");
    html.push_str(&MESSAGE_MAX.to_string());
    html.push_str("\" aria-label=\"Your message\" placeholder=\"Your Message\">");
    html.push_str(&echo_text(message));
    html.push_str("</textarea>\n");
    html.push_str(
        "<div><button class=\"btn btn-primary\" type=\"submit\">Send Message</button></div>\n",
    );
    html.push_str("</form>\n</div>\n<div class=\"stack-offset\">\n");
    html.push_str(
        "<div class=\"stat rule-accent\"><p class=\"eyebrow\">Email</p><p><a href=\"mailto:",
    );
    html.push_str(CONTACT_EMAIL);
    html.push_str("\">");
    html.push_str(CONTACT_EMAIL);
    html.push_str("</a></p></div>\n");
    html.push_str("<div class=\"stat rule-signature\"><p class=\"eyebrow\">Social</p>");
    html.push_str("<p><a href=\"#\">Instagram</a></p><p><a href=\"#\">Substack</a></p></div>\n");
    html.push_str("</div>\n</div>\n</section>\n");
}

fn render_banner(html: &mut String, banner: Banner, issues: &[ContactIssue]) {
    match banner {
        Banner::Accepted => {
            html.push_str("<p class=\"form-status\" role=\"status\">");
            html.push_str(&echo_text(ACCEPTED_NOTICE));
            html.push_str("</p>\n");
        }
        Banner::Expired => {
            html.push_str("<p class=\"form-status\" role=\"alert\">");
            html.push_str(&echo_text(CONTACT_EXPIRED));
            html.push_str("</p>\n");
        }
        Banner::Limited => {
            html.push_str("<p class=\"form-status\" role=\"alert\">");
            html.push_str(&echo_text(CONTACT_LIMITED));
            html.push_str("</p>\n");
        }
        Banner::Invalid if !issues.is_empty() => {
            html.push_str("<div class=\"form-status\" role=\"alert\"><p>The note needs a few changes.</p><ul>\n");
            for issue in issues {
                html.push_str("<li>");
                html.push_str(&echo_text(issue.message()));
                html.push_str("</li>\n");
            }
            html.push_str("</ul></div>\n");
        }
        Banner::None | Banner::Invalid => {}
    }
}

fn text_field(
    html: &mut String,
    kind: &str,
    name: &str,
    label: &str,
    placeholder: &str,
    value: &str,
    max: usize,
    autocomplete: &str,
) {
    html.push_str("<input class=\"field\" type=\"");
    html.push_str(kind);
    html.push_str("\" name=\"");
    html.push_str(name);
    html.push_str("\" required maxlength=\"");
    html.push_str(&max.to_string());
    html.push_str("\" aria-label=\"");
    html.push_str(&echo_attr(label));
    html.push_str("\" placeholder=\"");
    html.push_str(&echo_attr(placeholder));
    html.push_str("\" autocomplete=\"");
    html.push_str(autocomplete);
    html.push_str("\" value=\"");
    html.push_str(&echo_attr(value));
    html.push_str("\">\n");
}

fn render_footer(html: &mut String, year: i32) {
    html.push_str("<footer class=\"site-footer\"><p>© ");
    html.push_str(&year.to_string());
    html.push_str(" Indigo Bailey</p><p>Designed with intention</p></footer>\n");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page<'a>(banner: Banner, issues: &'a [ContactIssue]) -> PageView<'a> {
        PageView {
            year: 1999,
            csrf_token: "abc",
            name: "",
            email: "",
            message: "",
            issues,
            banner,
        }
    }

    #[test]
    fn document_carries_the_original_copy_and_metadata() {
        let html = render_page(&page(Banner::None, &[]));
        assert!(html.contains("<title>Indigo Bailey — Writer &amp; Creative</title>"));
        assert!(html.contains("https://indigobailey.life"));
        assert!(html.contains("content=\"en_US\""));
        assert!(html.contains("property=\"og:type\" content=\"website\""));
        assert!(html.contains("Writer · Creative · Storyteller"));
        assert!(html.contains("Words are the architecture"));
        assert!(html.contains("of feeling."));
        assert!(html.contains("North Carolina"));
        assert!(html.contains("Selected Writing"));
        assert!(html.contains("The Quiet Between"));
        assert!(html.contains("Pressed Flowers"));
        assert!(html.contains("On Borrowed Light"));
        assert!(html.contains("Midnight Correspondences"));
        assert!(html.contains("hello@indigobailey.life"));
        assert!(html.contains("href=\"mailto:hello@indigobailey.life\""));
        assert!(html.contains("© 1999 Indigo Bailey"));
        assert!(html.contains("Designed with intention"));
        assert!(html.contains("data-scroll-threshold=\"60\""));
        assert!(html.contains("data-mobile-max=\"768\""));
        assert!(html.contains("href=\"#work\""));
        assert!(html.contains("href=\"#about\""));
        assert!(html.contains("href=\"#contact\""));
        assert!(html.contains("type=\"submit\""));
        assert!(html.contains("src=\"/indigo-bailey-portrait.PNG\""));
        assert!(html.contains("name=\"csrf\" value=\"abc\""));
        assert!(!html.contains("javascript:"));
        assert!(!html.contains("onclick"));
        assert!(!html.contains("onfocus"));
    }

    #[test]
    fn rejected_fields_are_escaped_and_success_does_not_echo_them() {
        let mut view = page(Banner::Invalid, &[ContactIssue::NameEmpty]);
        view.name = "\"><script>alert(1)</script>";
        view.email = "not-an-email";
        view.message = "</textarea><script>alert(1)</script>\nline";
        let html = render_page(&view);
        assert!(html.contains("&quot;&gt;&lt;script&gt;"));
        assert!(html.contains("&lt;/textarea&gt;&lt;script&gt;"));
        assert!(!html.contains("</textarea><script>"));
        assert!(html.contains("Enter your name."));

        view.banner = Banner::Accepted;
        view.message = "secret-note-should-not-appear";
        let html = render_page(&view);
        assert!(html.contains(ACCEPTED_NOTICE));
        assert!(!html.contains("secret-note-should-not-appear"));
        assert!(!html.contains("Enter your name."));
    }

    #[test]
    fn expired_and_limited_banners_drop_posted_text() {
        let mut view = page(Banner::Expired, &[]);
        view.message = "secret-note-should-not-appear";
        let html = render_page(&view);
        assert!(html.contains(CONTACT_EXPIRED));
        assert!(!html.contains("secret-note-should-not-appear"));

        view.banner = Banner::Limited;
        let html = render_page(&view);
        assert!(html.contains(CONTACT_LIMITED));
        assert!(!html.contains("secret-note-should-not-appear"));
    }
}
