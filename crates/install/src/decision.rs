//! The table of section 3 of `docs/security-levels.md`.

/// The system setting of R-46 and D-079.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecurityLevel {
    /// A signature is mandatory.
    High,
    /// An app without an identified signature runs only with the user's consent.
    Medium,
    /// Everything runs, signed or not.
    Low,
}

/// The state of an app (section 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppState {
    /// Valid signature of a project key.
    System,
    /// Valid signature of another key.
    Signed,
    /// No signing block.
    Unsigned,
    /// A signing block that does not verify.
    Altered,
    /// The app id is bound to another key (or to none).
    Conflict,
}

impl AppState {
    /// The name written in the store and in the audit log.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Signed => "signed",
            Self::Unsigned => "unsigned",
            Self::Altered => "altered",
            Self::Conflict => "conflict",
        }
    }

    /// The reverse of [`AppState::as_str`].
    pub fn parse(text: &str) -> Option<Self> {
        [
            Self::System,
            Self::Signed,
            Self::Unsigned,
            Self::Altered,
            Self::Conflict,
        ]
        .into_iter()
        .find(|state| state.as_str() == text)
    }
}

/// What the system does with an app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    /// Go on.
    Run,
    /// Show the consent dialog; `strong` asks for the stronger warning.
    AskConsent {
        /// Whether the package is `altered` rather than `unsigned`.
        strong: bool,
    },
    /// Do not install or start the app.
    Refuse,
}

/// Applies the table of section 3.
pub fn decide(state: AppState, level: SecurityLevel) -> Decision {
    match (state, level) {
        (AppState::Conflict, _) => Decision::Refuse,
        (AppState::System | AppState::Signed, _) | (_, SecurityLevel::Low) => Decision::Run,
        (AppState::Unsigned | AppState::Altered, SecurityLevel::High) => Decision::Refuse,
        (AppState::Unsigned, SecurityLevel::Medium) => Decision::AskConsent { strong: false },
        (AppState::Altered, SecurityLevel::Medium) => Decision::AskConsent { strong: true },
    }
}
