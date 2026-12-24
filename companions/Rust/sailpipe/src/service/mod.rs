mod protocol;

use std::path::PathBuf;
use std::process::{self, Command};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use anyhow::{Context, Error, Result, anyhow};
use uuid::Uuid;
use win::job::Job;
use win::pipe::Listener;

use crate::frame::Framed;
use crate::session::{Account, Session};
use protocol::{
    AccountKind, Cmd, CodePurpose, Empty, Envelope, FirewallDone, Init, Login, SendCode,
};

const PIPE: &str = r"\\.\pipe\rail_base_pipeintl_service_pipe";
const LAUNCHER_NAME: &str = "nikke_launcher";
const CONNECT_TIMEOUT: Duration = Duration::from_secs(30);
const ENGLISH: u32 = 1033;
const FIREWALL_OPEN: i32 = 0;
const SUCCESS: u32 = 0;

pub struct Service {
    pub launcher: PathBuf,
    pub game_id: u64,
}

pub const EMAIL_CHANNEL: u32 = 131;

pub struct Helper {
    talk: Arc<Mutex<Conversation>>,
    _job: Job,
}

pub struct Answer<T>(Receiver<Result<T>>);

impl Service {
    pub fn start(&self) -> Result<Helper> {
        let pid = process::id();
        let listener =
            Listener::bind(&format!("{PIPE}{pid}")).context("could not create the pipe")?;
        let folder = self.launcher.join("intl_service");
        let child = Command::new(folder.join("intl_service.exe"))
            .arg(format!("--LauncherPID={pid}"))
            .arg(format!("--ParentName={LAUNCHER_NAME}"))
            .arg("--StartFrom=0")
            .current_dir(folder)
            .spawn()
            .context("could not start the sign in service")?;
        let job = Job::kill_on_drop(&child)?;
        let pipe = listener
            .accept_within(CONNECT_TIMEOUT)
            .context("the sign in service never opened the pipe")?;
        let talk = Conversation {
            pipe: Framed(pipe),
            seq: 0,
            game_id: self.game_id,
        };
        Ok(Helper {
            talk: Arc::new(Mutex::new(talk)),
            _job: job,
        })
    }
}

impl Helper {
    pub fn sign_in(&self, channel: u32, remembered: bool) -> Answer<Session> {
        self.run(move |talk| {
            talk.init()?;
            talk.sign_in(Login {
                channel: Some(channel),
                remembered: Some(remembered.into()),
                ..Default::default()
            })
        })
    }

    pub fn send_code(&self, email: String) -> Answer<()> {
        self.run(move |talk| {
            talk.init()?;
            talk.send_code(email)
        })
    }

    pub fn enter_code(&self, email: String, code: String) -> Answer<Session> {
        self.run(move |talk| {
            talk.sign_in(Login {
                channel: Some(EMAIL_CHANNEL),
                email: Some(email),
                remembered: Some(false.into()),
                code: Some(code),
            })
        })
    }

    fn run<T: Send + 'static>(
        &self,
        step: impl FnOnce(&mut Conversation) -> Result<T> + Send + 'static,
    ) -> Answer<T> {
        let talk = self.talk.clone();
        let (finished, answer) = mpsc::channel();
        thread::spawn(move || {
            let result = match talk.lock() {
                Ok(mut talk) => step(&mut talk),
                Err(_) => Err(anyhow!("an earlier sign in step panicked")),
            };
            let _ = finished.send(result);
        });
        Answer(answer)
    }
}

impl<T> Answer<T> {
    pub fn wait(&self, timeout: Duration) -> Option<Result<T>> {
        match self.0.recv_timeout(timeout) {
            Ok(result) => Some(result),
            Err(RecvTimeoutError::Timeout) => None,
            Err(RecvTimeoutError::Disconnected) => {
                Some(Err(anyhow!("the sign in thread panicked")))
            }
        }
    }
}

struct Conversation {
    pipe: Framed<0>,
    seq: u64,
    game_id: u64,
}

impl Conversation {
    fn init(&mut self) -> Result<()> {
        let init = Init {
            game_id: Some(self.game_id),
            session_id: Some(Uuid::new_v4().simple().to_string()),
            language: Some(ENGLISH),
            email_channel: Some(EMAIL_CHANNEL),
        };
        self.ask(
            Cmd::InitDone,
            Envelope {
                init: Some(init),
                ..Envelope::of(Cmd::Init)
            },
        )?;
        Ok(())
    }

    fn send_code(&mut self, email: String) -> Result<()> {
        let request = SendCode {
            kind: AccountKind::Email.into(),
            account: email,
            purpose: Some(CodePurpose::Login.into()),
        };
        let request = Envelope {
            send_code: Some(request),
            ..Envelope::of(Cmd::SendCode)
        };
        let sent = self
            .ask(Cmd::SendCodeDone, request)?
            .code_sent
            .context("empty answer to the code request")?;
        match sent.result {
            Some(SUCCESS) => Ok(()),
            _ => Err(refusal(sent.code, sent.message, sent.detail)),
        }
    }

    fn sign_in(&mut self, login: Login) -> Result<Session> {
        let login = Envelope {
            login: Some(login),
            ..Envelope::of(Cmd::Login)
        };
        let signed_in = self
            .ask(Cmd::LoginDone, login)?
            .signed_in
            .context("empty sign in answer")?;
        let account = signed_in
            .account
            .filter(|account| !account.is_empty())
            .ok_or_else(|| refusal(signed_in.code, signed_in.message, signed_in.detail))?;
        let question = Envelope {
            compliance: Some(Empty {}),
            ..Envelope::of(Cmd::Compliance)
        };
        let compliance = self
            .ask(Cmd::ComplianceDone, question)?
            .compliance_found
            .context("empty age check answer")?;
        let result = compliance
            .result
            .ok_or_else(|| refusal(compliance.code, compliance.message, None))?;
        let region = match result.region.filter(|region| !region.is_empty()) {
            Some(region) => region,
            None => self.country()?,
        };
        Ok(Session {
            account: Account::parse(&account)?,
            region,
            adult_status: result.adult_status.context("no age status")?,
        })
    }

    fn country(&mut self) -> Result<String> {
        let question = Envelope {
            country: Some(Empty {}),
            ..Envelope::of(Cmd::Country)
        };
        let country = self
            .ask(Cmd::CountryDone, question)?
            .country_found
            .context("empty country answer")?;
        country
            .region
            .filter(|region| !region.is_empty())
            .ok_or_else(|| refusal(country.code, country.message, None))
    }

    fn ask(&mut self, done: Cmd, question: Envelope) -> Result<Envelope> {
        self.send(question)?;
        loop {
            let message: Envelope = self
                .pipe
                .receive()?
                .context("the sign in service closed the pipe")?;
            match Cmd::try_from(message.cmd) {
                Ok(cmd) if cmd == done => return Ok(message),
                Ok(Cmd::Firewall) => self.send(Envelope {
                    answers: message.seq,
                    firewall_done: Some(FirewallDone {
                        result: FIREWALL_OPEN,
                    }),
                    ..Envelope::of(Cmd::FirewallDone)
                })?,
                _ => println!("the sign in service sent {}", message.cmd),
            }
        }
    }

    fn send(&mut self, message: Envelope) -> Result<()> {
        self.seq += 1;
        self.pipe.send(&Envelope {
            seq: Some(self.seq),
            ..message
        })
    }
}

fn refusal(code: Option<u32>, message: Option<String>, detail: Option<String>) -> Error {
    let reason = detail
        .filter(|detail| !detail.is_empty())
        .or(message)
        .unwrap_or_default();
    anyhow!("Level Infinite said {} {reason}", code.unwrap_or_default())
}
