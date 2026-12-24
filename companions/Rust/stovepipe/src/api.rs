use std::error::Error;
use std::fmt::{self, Display, Formatter};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use ureq::Agent;
use uuid::Uuid;

use crate::provider::Provider;
use crate::region::Region;

const POLICY: &str = "https://api.onstove.com/ngds/v1.1/client/policy/total";
const QR: &str = "https://api.onstove.com/auth-secure/v1.0/qr";
const SOCIAL: &str = "https://api.onstove.com/sim";
const SECURE: &str = "https://s-api.onstove.com";
const CLIENT_ID: &str = "5faa0926311687ccc34a598d9640a48909a86a0e93afdf586ab088a3d01a93d3";
const LINE_CLIENT_ID: &str = "2007487703";
const LAUNCHER: &str = "STOVE_LAUNCHER_VER.3.2.29.736";
const NOT_SIGNED_YET: i64 = 91032;
const TIMEOUT: Duration = Duration::from_secs(15);

#[derive(Deserialize)]
struct Envelope {
    code: i64,
    #[serde(default)]
    message: String,
    #[serde(default)]
    value: Value,
}

impl Envelope {
    fn read(mut answer: ureq::http::Response<ureq::Body>) -> Result<Self> {
        let status = answer.status();
        answer
            .body_mut()
            .read_json()
            .with_context(|| format!("unreadable answer (http {status})"))
    }

    fn open<T: DeserializeOwned>(self) -> Result<T> {
        if self.code != 0 {
            return Err(Refusal {
                code: self.code,
                message: self.message,
            }
            .into());
        }
        serde_json::from_value(self.value).context("unexpected answer")
    }
}

#[derive(Debug)]
pub struct Refusal {
    pub code: i64,
    message: String,
}

impl Display for Refusal {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        write!(f, "STOVE said {} {}", self.code, self.message)
    }
}

impl Error for Refusal {}

#[derive(Deserialize)]
struct LoginState {
    state: String,
}

#[derive(Deserialize)]
pub struct SocialLogin {
    state: String,
    #[serde(rename = "popup_url")]
    pub url: String,
}

#[derive(Deserialize)]
pub struct SocialToken {
    sns_type: String,
    sns_access_token: String,
}

#[derive(Deserialize)]
pub struct QrLogin {
    session: String,
    pub url: String,
}

#[derive(Deserialize)]
struct QrState {
    status: QrStatus,
}

#[derive(Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum QrStatus {
    Init,
    Ongoing,
    Success,
    Close,
}

pub enum Credential {
    Qr(QrLogin),
    Social(SocialToken),
    Remembered { refresh_token: String },
}

impl Credential {
    fn provider(&self) -> (&str, Value) {
        match self {
            Self::Social(social) => {
                let mut data = json!({ "token": social.sns_access_token });
                if social.sns_type == Provider::Line.code() {
                    data["sns_client_id"] = LINE_CLIENT_ID.into();
                }
                (&social.sns_type, data)
            }
            Self::Qr(qr) => ("QR", json!({ "qr_login_session": qr.session })),
            Self::Remembered { refresh_token } => ("RT", json!({ "refresh_token": refresh_token })),
        }
    }
}

#[derive(Deserialize)]
pub struct Session {
    access_token: String,
    pub refresh_token: String,
}

#[derive(Deserialize)]
struct GameSession {
    access_token: String,
    refresh_token: String,
    expires_in: Option<u64>,
    expire_in: Option<u64>,
    #[serde(default)]
    member: Member,
    #[serde(default)]
    user: User,
}

#[derive(Deserialize, Default)]
struct Member {
    member_no: Option<Value>,
}

#[derive(Deserialize, Default)]
struct User {
    user_id: Option<String>,
}

pub struct Api {
    agent: Agent,
    region: Region,
    device: String,
    transaction: String,
}

impl Api {
    pub fn new(device: String, lang: &str) -> Result<Self> {
        let agent: Agent = Agent::config_builder()
            .timeout_global(Some(TIMEOUT))
            .http_status_as_error(false)
            .https_only(true)
            .build()
            .into();
        let region = agent
            .get(POLICY)
            .query("type", "SC")
            .query("policy_grp", "launcher")
            .query("client_lang", lang)
            .call()
            .context("could not reach STOVE")?;
        let region = Envelope::read(region)?.open()?;
        Ok(Self {
            agent,
            region,
            device,
            transaction: Uuid::new_v4().to_string(),
        })
    }

    pub fn social_login(&self, provider: Provider) -> Result<SocialLogin> {
        let mut login = json!({
            "client_id": "",
            "service_id": "",
            "game_no": 0,
            "inflow_path": "NONE",
            "redirect_url": "https://www.onstove.com",
            "forever": false,
            "sign_type": "sl",
            "transfer_mode": "",
            "state": "",
        });
        let registered: LoginState =
            self.post(&format!("{SOCIAL}/state/regist/popupdata"), &[], &login)?;
        login["state"] = registered.state.into();
        login["sns_type"] = provider.code().into();
        login["callback_url"] = format!("{SOCIAL}/oauth/callback").into();
        login["style_type"] = "".into();
        login["captcha"] = json!({ "captchaToken": "" });
        login["gds_info"] = json!(self.region);
        self.post(&format!("{SECURE}/sim/lv2/oauth/code"), &[], &login)
    }

    pub fn credential(&self, login: &SocialLogin) -> Result<Option<Credential>> {
        let envelope = self.check(&format!("{SOCIAL}/oauth/sl/check/{}", login.state))?;
        if envelope.code == NOT_SIGNED_YET {
            return Ok(None);
        }
        envelope.open().map(|token| Some(Credential::Social(token)))
    }

    pub fn qr_login(&self) -> Result<QrLogin> {
        let body = json!({
            "login_type": "QR_LOGIN_LAUNCHER",
            "width": 180,
            "height": 180,
            "gds_info": self.region,
        });
        self.post(QR, &[], &body)
    }

    pub fn qr_status(&self, login: &QrLogin) -> Result<QrStatus> {
        let state: QrState = self
            .check(&format!("{QR}/status?session={}", login.session))?
            .open()?;
        Ok(state.status)
    }

    pub fn sign_in(&self, credential: &Credential) -> Result<Session> {
        let (provider, data) = credential.provider();
        let body = json!({
            "client_id": CLIENT_ID,
            "service_id": "Launcher",
            "provider_cd": provider,
            "provider_data": data,
            "gds_info": self.region,
        });
        self.post(&format!("{SECURE}/sign/v2.1/pc/signin"), &[], &body)
    }

    pub fn game_info(&self, session: &Session, game_id: &str) -> Result<Value> {
        let body = json!({
            "device_info": { "device_key": "" },
            "gds_info": self.region,
            "skip_provider_check": false,
            "skip_session_check": false,
        });
        let bearer = format!("bearer {}", session.access_token);
        let headers = [
            ("Authorization", bearer.as_str()),
            ("Captcha-Token", ""),
            ("market-name", "PC_MARKET"),
        ];
        let game: GameSession = self.post(
            &format!("{SECURE}/gc/v1.4/check/{game_id}"),
            &headers,
            &body,
        )?;
        self.launch_info(game_id, game)
    }

    fn launch_info(&self, game_id: &str, game: GameSession) -> Result<Value> {
        let mut info = json!({
            "game_id": game_id,
            "access_token": game.access_token,
            "refresh_token": game.refresh_token,
            "env": "live",
            "gds_isdefault_yn": "n",
            "gds_nation": self.region.nation,
            "gds_regulation": self.region.regulation,
            "gds_timezone": self.region.timezone,
            "gds_utcoffset": self.region.utc_offset.to_string(),
            "language": self.region.lang,
        });
        let member_no = game.member.member_no.map(|no| match no {
            Value::String(no) => no,
            no => no.to_string(),
        });
        let expire_time = game
            .expires_in
            .map(|left| anyhow::Ok(now_ms()?.saturating_add(left).to_string()))
            .transpose()?;
        let optional = [
            ("expire_in", game.expire_in.map(|left| left.to_string())),
            ("expire_time", expire_time),
            ("member_no", member_no),
            ("guid", game.user.user_id),
        ];
        for (key, value) in optional {
            if let Some(value) = value.filter(|value| !value.is_empty()) {
                info[key] = value.into();
            }
        }
        Ok(info)
    }

    fn check(&self, url: &str) -> Result<Envelope> {
        let answer = self
            .agent
            .get(url)
            .call()
            .context("could not check the sign in")?;
        Envelope::read(answer)
    }

    fn post<T: DeserializeOwned>(
        &self,
        url: &str,
        headers: &[(&str, &str)],
        body: &Value,
    ) -> Result<T> {
        let mut request = self
            .agent
            .post(url)
            .header("User-Agent", "STOVEAPIClient/3.0")
            .header("Transaction-ID", &self.transaction)
            .header("Caller-ID", LAUNCHER)
            .header("Caller-Detail", &self.device)
            .header("X-Lang", &self.region.lang)
            .header("X-Nation", &self.region.nation)
            .header("X-Timezone", &self.region.timezone)
            .header("X-Utc-Offset", self.region.utc_offset.to_string());
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        Envelope::read(request.send_json(body)?)
            .and_then(Envelope::open)
            .with_context(|| url.to_string())
    }
}

fn now_ms() -> Result<u64> {
    let elapsed = SystemTime::now().duration_since(UNIX_EPOCH)?;
    Ok(elapsed.as_millis().try_into()?)
}
