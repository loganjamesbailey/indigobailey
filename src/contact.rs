//! Contact form checks.
//!
//! A valid note is acknowledged and dropped. The process does not store it,
//! log it, or hand it to another service.

pub const NAME_MAX: usize = 80;
pub const EMAIL_MAX: usize = 254;
pub const MESSAGE_MAX: usize = 4_000;
pub const NAME_BYTES_MAX: usize = 512;
pub const MESSAGE_BYTES_MAX: usize = 16_000;

pub const ACCEPTED_NOTICE: &str = "Checked and dropped. This site does not store or send messages. Write to hello@indigobailey.life.";
pub const CONTACT_EXPIRED: &str = "This form is out of date. Reload the page and try again.";
pub const CONTACT_LIMITED: &str = "Too many notes in a short time. Wait a minute and try again.";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContactIssue {
    NameEmpty,
    NameTooLong,
    EmailEmpty,
    EmailInvalid,
    MessageEmpty,
    MessageTooLong,
    DisallowedChars,
}

impl ContactIssue {
    pub fn message(self) -> &'static str {
        match self {
            ContactIssue::NameEmpty => "Enter your name.",
            ContactIssue::NameTooLong => "Name must be 80 characters or fewer.",
            ContactIssue::EmailEmpty => "Enter your email address.",
            ContactIssue::EmailInvalid => "Enter an email address like name@example.com.",
            ContactIssue::MessageEmpty => "Enter a message.",
            ContactIssue::MessageTooLong => "Message must be 4000 characters or fewer.",
            ContactIssue::DisallowedChars => "Remove special control characters and try again.",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContactInput {
    pub name: String,
    pub email: String,
    pub message: String,
}

pub fn validate_contact(input: &ContactInput) -> Result<(), Vec<ContactIssue>> {
    let name = input.name.trim();
    let email = input.email.trim();
    let message = normalize_message(input.message.trim());

    let mut issues = Vec::new();

    if contains_disallowed(name, false)
        || contains_disallowed(&message, true)
        || contains_disallowed(email, false)
    {
        issues.push(ContactIssue::DisallowedChars);
    }

    if name.is_empty() {
        issues.push(ContactIssue::NameEmpty);
    } else if name.chars().count() > NAME_MAX || name.len() > NAME_BYTES_MAX {
        issues.push(ContactIssue::NameTooLong);
    }

    if email.is_empty() {
        issues.push(ContactIssue::EmailEmpty);
    } else if !valid_email(email) {
        issues.push(ContactIssue::EmailInvalid);
    }

    if message.is_empty() {
        issues.push(ContactIssue::MessageEmpty);
    } else if message.chars().count() > MESSAGE_MAX || message.len() > MESSAGE_BYTES_MAX {
        issues.push(ContactIssue::MessageTooLong);
    }

    if issues.is_empty() {
        Ok(())
    } else {
        Err(issues)
    }
}

fn normalize_message(message: &str) -> String {
    message.replace("\r\n", "\n").replace('\r', "\n")
}

fn contains_disallowed(value: &str, allow_line_breaks: bool) -> bool {
    value.chars().any(|c| disallowed(c, allow_line_breaks))
}

fn disallowed(c: char, allow_line_breaks: bool) -> bool {
    if allow_line_breaks && (c == '\n' || c == '\t') {
        return false;
    }
    c.is_control()
        || ('\u{202A}'..='\u{202E}').contains(&c)
        || ('\u{2066}'..='\u{2069}').contains(&c)
        || c == '\u{FEFF}'
}

fn valid_email(email: &str) -> bool {
    if email.len() > EMAIL_MAX || !email.is_ascii() {
        return false;
    }
    let mut parts = email.split('@');
    let (Some(local), Some(domain)) = (parts.next(), parts.next()) else {
        return false;
    };
    if parts.next().is_some() || local.is_empty() || local.len() > 64 || domain.is_empty() {
        return false;
    }
    local_ok(local) && domain_ok(domain)
}

fn local_ok(local: &str) -> bool {
    if local.starts_with('.') || local.ends_with('.') || local.contains("..") {
        return false;
    }
    local
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '%' | '+' | '-'))
}

fn domain_ok(domain: &str) -> bool {
    let Some((_, tld)) = domain.rsplit_once('.') else {
        return false;
    };
    if tld.len() < 2 {
        return false;
    }
    domain.split('.').all(|label| {
        !label.is_empty()
            && label.len() <= 63
            && !label.starts_with('-')
            && !label.ends_with('-')
            && label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn note(name: &str, email: &str, message: &str) -> ContactInput {
        ContactInput {
            name: name.to_string(),
            email: email.to_string(),
            message: message.to_string(),
        }
    }

    #[test]
    fn accepts_a_normal_note() {
        assert!(validate_contact(&note(
            "  Indigo  ",
            "Hello@Example.com",
            "  A short note.  "
        ))
        .is_ok());
    }

    #[test]
    fn rejects_empty_fields() {
        let err = validate_contact(&note("  ", "", "\n")).unwrap_err();
        assert!(err.contains(&ContactIssue::NameEmpty));
        assert!(err.contains(&ContactIssue::EmailEmpty));
        assert!(err.contains(&ContactIssue::MessageEmpty));
    }

    #[test]
    fn rejects_bad_emails() {
        for email in [
            "not-an-email",
            "a@b",
            "a@b.c",
            "a b@c.com",
            "foo@bar.com\nBcc: x",
            "@bar.com",
            "foo@",
            "foo@@bar.com",
            ".foo@bar.com",
            "foo..bar@bar.com",
        ] {
            let err = validate_contact(&note("Indigo", email, "Hello")).unwrap_err();
            assert!(
                err.contains(&ContactIssue::EmailInvalid)
                    || err.contains(&ContactIssue::DisallowedChars),
                "{email}: {err:?}"
            );
        }
    }

    #[test]
    fn rejects_overlong_and_control_characters() {
        let long_name = "n".repeat(NAME_MAX + 1);
        let err = validate_contact(&note(&long_name, "a@b.co", "Hi")).unwrap_err();
        assert_eq!(err, vec![ContactIssue::NameTooLong]);

        let long_message = "m".repeat(MESSAGE_MAX + 1);
        let err = validate_contact(&note("Indigo", "a@b.co", &long_message)).unwrap_err();
        assert_eq!(err, vec![ContactIssue::MessageTooLong]);

        let err = validate_contact(&note("In\u{202E}digo", "a@b.co", "Hi")).unwrap_err();
        assert!(err.contains(&ContactIssue::DisallowedChars));
    }

    #[test]
    fn messages_are_static() {
        let text = ContactIssue::EmailInvalid.message();
        assert!(!text.is_empty());
        assert!(!text.contains('<'));
    }
}
