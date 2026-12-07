//! Indigo Bailey portfolio.
//!
//! The page is rendered on the server from a fixed content model. Interactive
//! chrome (scrolled navigation, mobile menu) is a small same-origin script.
//! The contact form is checked here and then discarded: nothing is stored or sent.

#![deny(unsafe_code)]

mod assets;
mod contact;
mod content;
mod escape;
mod http;
mod nav;
mod render;
mod timeutil;

pub use contact::{validate_contact, ContactInput, ContactIssue, ACCEPTED_NOTICE};
pub use content::{CONTACT_EMAIL, DESCRIPTION, SITE_URL, TITLE};
pub use http::{router, AppState, BODY_LIMIT};
pub use nav::SCROLL_ELEVATION_PX;
pub use render::{render_page, Banner, PageView};
pub use timeutil::year_from_unix_seconds;
