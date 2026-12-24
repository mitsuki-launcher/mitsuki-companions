use std::fmt::{self, Display, Formatter};

#[derive(Clone, Copy)]
pub enum Provider {
    Google,
    Facebook,
    Apple,
    Twitter,
    Line,
    Naver,
}

impl Provider {
    pub fn code(self) -> &'static str {
        match self {
            Self::Google => "GP",
            Self::Facebook => "FB",
            Self::Apple => "APPLE",
            Self::Twitter => "TW",
            Self::Line => "LINE",
            Self::Naver => "NAVER",
        }
    }
}

impl Display for Provider {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        f.write_str(match self {
            Self::Google => "Google",
            Self::Facebook => "Facebook",
            Self::Apple => "Apple",
            Self::Twitter => "X",
            Self::Line => "LINE",
            Self::Naver => "NAVER",
        })
    }
}
