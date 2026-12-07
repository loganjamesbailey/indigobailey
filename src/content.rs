//! Fixed copy for the portfolio. This is the whole site's writing.

pub const SITE_URL: &str = "https://indigobailey.life";
pub const TITLE: &str = "Indigo Bailey — Writer & Creative";
pub const DESCRIPTION: &str = "The personal brand and creative writing portfolio of Indigo Bailey.";
pub const CONTACT_EMAIL: &str = "hello@indigobailey.life";
pub const SITE_NAME: &str = "Indigo Bailey";

pub struct NavLink {
    pub label: &'static str,
    pub href: &'static str,
}

pub const NAV_LINKS: &[NavLink] = &[
    NavLink {
        label: "About",
        href: "#about",
    },
    NavLink {
        label: "Work",
        href: "#work",
    },
    NavLink {
        label: "Contact",
        href: "#contact",
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Accent {
    Accent,
    Signature,
    Secondary,
    PrimaryDark,
}

impl Accent {
    pub fn class(self) -> &'static str {
        match self {
            Accent::Accent => "work-stripe-accent",
            Accent::Signature => "work-stripe-signature",
            Accent::Secondary => "work-stripe-secondary",
            Accent::PrimaryDark => "work-stripe-primary-dark",
        }
    }
}

pub struct Work {
    pub title: &'static str,
    pub slug: &'static str,
    pub category: &'static str,
    pub description: &'static str,
    pub accent: Accent,
}

pub const WORKS: &[Work] = &[
    Work {
        title: "The Quiet Between",
        slug: "the-quiet-between",
        category: "Fiction",
        description: "A collection of interconnected stories exploring the silences that shape families — what goes unsaid, what echoes through generations.",
        accent: Accent::Accent,
    },
    Work {
        title: "Pressed Flowers",
        slug: "pressed-flowers",
        category: "Poetry",
        description: "Poems rooted in the natural world and the Victorian language of flowers. Each piece preserves a moment, a feeling, a season.",
        accent: Accent::Signature,
    },
    Work {
        title: "On Borrowed Light",
        slug: "on-borrowed-light",
        category: "Essay",
        description: "Personal essays on motherhood, memory, and the way we construct meaning from fragments of lived experience.",
        accent: Accent::Secondary,
    },
    Work {
        title: "Midnight Correspondences",
        slug: "midnight-correspondences",
        category: "Fiction",
        description: "An epistolary novella told through letters never sent — exploring love, regret, and the stories we tell ourselves in the dark.",
        accent: Accent::PrimaryDark,
    },
];

pub struct Stat {
    pub label: &'static str,
    pub value: &'static str,
    pub rule: &'static str,
}

pub const ABOUT_STATS: &[Stat] = &[
    Stat {
        label: "Focus",
        value: "Fiction · Essay · Poetry",
        rule: "rule-accent",
    },
    Stat {
        label: "Themes",
        value: "Memory · Identity · Nature · Silence",
        rule: "rule-signature",
    },
    Stat {
        label: "Based In",
        value: "North Carolina",
        rule: "rule-secondary",
    },
];

pub const ABOUT_PARAGRAPHS: &[&str] = &[
    "Indigo Bailey is a writer and creative whose work explores the tension between silence and expression, memory and invention. With a voice shaped by both classical literature and lived experience, her writing moves between the personal and the universal.",
    "Her creative practice spans fiction, essay, and poetry — always searching for the precise word that makes a reader pause, reconsider, and feel something shift beneath the surface.",
    "Based in North Carolina, she draws inspiration from the natural world, Victorian literature, and the quiet moments that contain multitudes.",
];
