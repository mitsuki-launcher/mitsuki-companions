use std::fmt::{self, Display, Formatter};
use std::time::Duration;

use anyhow::{Context, Result};
use gui::Prompt;

use crate::memory::Memory;
use crate::service::{Answer, EMAIL_CHANNEL, Service};
use crate::session::Session;

const POLL: Duration = Duration::from_millis(200);
const RESUME_TIMEOUT: Duration = Duration::from_secs(45);

#[derive(Clone, Copy)]
pub enum Method {
    Google,
    Facebook,
    Apple,
    Twitter,
    Line,
    Email,
}

impl Method {
    pub const ALL: [Self; 6] = [
        Self::Google,
        Self::Facebook,
        Self::Apple,
        Self::Twitter,
        Self::Line,
        Self::Email,
    ];

    fn channel(self) -> u32 {
        match self {
            Self::Facebook => 4,
            Self::Google => 6,
            Self::Twitter => 9,
            Self::Line => 14,
            Self::Apple => 15,
            Self::Email => EMAIL_CHANNEL,
        }
    }

    fn place(self) -> &'static str {
        match self {
            Self::Google => "your browser",
            _ => "the window that opens",
        }
    }
}

impl Display for Method {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        f.write_str(match self {
            Self::Google => "Google",
            Self::Facebook => "Facebook",
            Self::Apple => "Apple",
            Self::Twitter => "X",
            Self::Line => "LINE",
            Self::Email => "Email",
        })
    }
}

pub struct SignIn {
    pub service: Service,
    pub memory: Memory,
}

impl SignIn {
    pub fn resume(&self) -> Result<Option<Session>> {
        let Some(channel) = self.memory.channel()? else {
            return Ok(None);
        };
        self.service
            .start()?
            .sign_in(channel, true)
            .wait(RESUME_TIMEOUT)
            .context("the sign in service took too long")?
            .map(Some)
    }

    pub fn with(&self, method: Method, prompt: &Prompt) -> Result<Session> {
        let session = match method {
            Method::Email => self.with_email(prompt)?,
            _ => {
                prompt.busy(format!(
                    "Finish signing in with {method} in {}",
                    method.place()
                ))?;
                let helper = self.service.start()?;
                finish(&helper.sign_in(method.channel(), false), prompt)??
            }
        };
        self.memory.remember(method.channel())?;
        Ok(session)
    }

    fn with_email(&self, prompt: &Prompt) -> Result<Session> {
        let email = prompt.enter("The email of your Level Infinite account", "Send a code")?;
        prompt.busy("Sending the code. Solve the captcha if a window opens")?;
        let helper = self.service.start()?;
        finish(&helper.send_code(email.clone()), prompt)??;
        let mut question = format!("Enter the code sent to {email}");
        loop {
            let code = prompt.enter(question, "Sign in")?;
            prompt.busy("Signing in")?;
            match finish(&helper.enter_code(email.clone(), code), prompt)? {
                Ok(session) => return Ok(session),
                Err(e) => question = format!("{e}. Try the code again"),
            }
        }
    }
}

fn finish<T>(answer: &Answer<T>, prompt: &Prompt) -> Result<Result<T>> {
    loop {
        if let Some(result) = answer.wait(Duration::ZERO) {
            return Ok(result);
        }
        prompt.pause(POLL)?;
    }
}
