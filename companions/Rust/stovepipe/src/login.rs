use std::fmt::{self, Display, Formatter};
use std::time::{Duration, Instant};

use anyhow::{Result, bail};
use gui::Prompt;
use serde_json::Value;

use crate::api::{Api, Credential, QrStatus, Refusal};
use crate::browser;
use crate::provider::Provider;
use crate::vault::Vault;

const NO_ACCOUNT: i64 = 41007;
const TERMS_NOT_ACCEPTED: i64 = 406401;
const SIGN_UP: &str = "https://accounts.onstove.com/login";
const POLL: Duration = Duration::from_secs(5);
const TIMEOUT: Duration = Duration::from_secs(300);

#[derive(Clone, Copy)]
pub enum Method {
    Social(Provider),
    Qr,
}

impl Method {
    pub const ALL: [Self; 7] = [
        Self::Social(Provider::Google),
        Self::Social(Provider::Facebook),
        Self::Social(Provider::Apple),
        Self::Social(Provider::Twitter),
        Self::Social(Provider::Line),
        Self::Social(Provider::Naver),
        Self::Qr,
    ];
}

impl Display for Method {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self {
            Self::Social(provider) => provider.fmt(f),
            Self::Qr => f.write_str("QR code"),
        }
    }
}

pub struct Login {
    pub api: Api,
    pub vault: Vault,
    pub game_id: String,
}

impl Login {
    pub fn resume(&self) -> Result<Option<Value>> {
        let Some(refresh_token) = self.vault.session()? else {
            return Ok(None);
        };
        let session = self
            .api
            .sign_in(&Credential::Remembered { refresh_token })?;
        self.vault.save_session(&session.refresh_token)?;
        self.api.game_info(&session, &self.game_id).map(Some)
    }

    pub fn sign_in(&self, method: Method, prompt: &Prompt) -> Result<Value> {
        let credential = match method {
            Method::Social(provider) => self.browse(provider, prompt)?,
            Method::Qr => self.scan(prompt)?,
        };

        prompt.busy("Signing in to STOVE")?;
        let session = retry_after(
            NO_ACCOUNT,
            prompt,
            "This account is not on STOVE yet. Sign up with it first.",
            SIGN_UP,
            || self.api.sign_in(&credential),
        )?;
        self.vault.save_session(&session.refresh_token)?;
        let terms = format!(
            "https://policy.onstove.com?inflow_path=CP_PAGE&game_id={}",
            self.game_id
        );
        retry_after(
            TERMS_NOT_ACCEPTED,
            prompt,
            "You need to accept the terms of this game first.",
            &terms,
            || self.api.game_info(&session, &self.game_id),
        )
    }

    fn browse(&self, provider: Provider, prompt: &Prompt) -> Result<Credential> {
        prompt.busy("Opening your browser")?;
        let login = self.api.social_login(provider)?;
        browser::open(&login.url)?;
        prompt.busy(format!("Finish signing in with {provider} in your browser"))?;
        wait(prompt, || self.api.credential(&login))
    }

    fn scan(&self, prompt: &Prompt) -> Result<Credential> {
        prompt.busy("Getting a QR code")?;
        let login = self.api.qr_login()?;
        prompt.scan("Scan this with the STOVE app", &login.url)?;
        wait(prompt, || match self.api.qr_status(&login)? {
            QrStatus::Init => Ok(None),
            QrStatus::Ongoing => prompt.busy("Confirm it on your phone").map(|()| None),
            QrStatus::Success => Ok(Some(())),
            QrStatus::Close => bail!("The QR code expired"),
        })?;
        Ok(Credential::Qr(login))
    }
}

fn wait<T>(prompt: &Prompt, check: impl Fn() -> Result<Option<T>>) -> Result<T> {
    let deadline = Instant::now() + TIMEOUT;
    while Instant::now() < deadline {
        if let Some(done) = check()? {
            return Ok(done);
        }
        prompt.pause(POLL)?;
    }
    bail!("The sign in was never finished")
}

fn retry_after<T>(
    code: i64,
    prompt: &Prompt,
    problem: &str,
    page: &str,
    call: impl Fn() -> Result<T>,
) -> Result<T> {
    loop {
        match call() {
            Err(e) if e.downcast_ref::<Refusal>().is_some_and(|r| r.code == code) => {
                prompt.ask(problem, "Open in browser")?;
                browser::open(page)?;
                prompt.ask("Come back here when you are done.", "Continue")?;
                prompt.busy("Signing in to STOVE")?;
            }
            result => return result,
        }
    }
}
