//! The inboxes of a product's Admin area, and their words.

/// An inbox in the Admin area.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Inbox {
    Privacy,
    Support,
    /// What a product's experts answered, waiting for its admin.
    Answers,
    /// What they noted, waiting for its admin.
    Notes,
    Feedback,
    Access,
}

impl Inbox {
    /// Every inbox, in the order the page and pane list them: the ones
    /// with a date to answer by first.
    pub const ALL: [Inbox; 6] = [
        Inbox::Privacy,
        Inbox::Support,
        Inbox::Answers,
        Inbox::Notes,
        Inbox::Feedback,
        Inbox::Access,
    ];

    /// Its heading in the Admin inbox.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Inbox::Privacy => "Privacy requests",
            Inbox::Support => "Support requests",
            Inbox::Answers => "Experts' answers",
            Inbox::Notes => "Experts' notes",
            Inbox::Feedback => "Feedback",
            Inbox::Access => "Access requests",
        }
    }

    /// The line under its heading.
    #[must_use]
    pub fn about(self) -> &'static str {
        match self {
            Inbox::Privacy => "People asking about their data. Each has a date to answer by.",
            Inbox::Support => "People who asked for help.",
            Inbox::Answers => "What experts answered that you haven't replied to.",
            Inbox::Notes => "What experts noted that you haven't replied to or taken up.",
            Inbox::Feedback => "What people sent about the app.",
            Inbox::Access => "People asking to be given a role.",
        }
    }

    /// `count` of them in words, such as `2 privacy requests`, or `None`
    /// for none.
    #[must_use]
    pub fn waiting(self, count: u32) -> Option<String> {
        let (one, more) = match self {
            Inbox::Privacy => ("privacy request", "privacy requests"),
            Inbox::Support => ("support request", "support requests"),
            Inbox::Answers => ("expert's answer", "experts' answers"),
            Inbox::Notes => ("expert's note", "experts' notes"),
            Inbox::Feedback => ("new piece of feedback", "new pieces of feedback"),
            Inbox::Access => ("access request", "access requests"),
        };
        match count {
            0 => None,
            1 => Some(format!("1 {one}")),
            n => Some(format!("{n} {more}")),
        }
    }

    /// What the page shows beside its heading: `2 waiting`, `3 new`,
    /// `Nothing waiting`, or nothing when the product doesn't count it.
    #[must_use]
    pub fn badge(self, count: Option<u32>) -> Option<String> {
        let word = match self {
            Inbox::Feedback => "new",
            _ => "waiting",
        };
        count.map(|count| match count {
            0 => format!("Nothing {word}"),
            n => format!("{n} {word}"),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_read_as_words() {
        assert_eq!(Inbox::Access.waiting(0), None);
        assert_eq!(
            Inbox::Access.waiting(1).as_deref(),
            Some("1 access request")
        );
        assert_eq!(Inbox::Notes.waiting(2).as_deref(), Some("2 experts' notes"));
        assert_eq!(Inbox::Support.badge(Some(2)).as_deref(), Some("2 waiting"));
        assert_eq!(
            Inbox::Feedback.badge(Some(0)).as_deref(),
            Some("Nothing new")
        );
        assert_eq!(Inbox::Feedback.badge(None), None);
    }
}
