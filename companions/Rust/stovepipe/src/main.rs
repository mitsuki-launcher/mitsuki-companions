#![windows_subsystem = "windows"]

use std::env;
use std::ffi::OsString;
use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;

use anyhow::{Context, Result};
use gui::Prompt;
use lexopt::{Arg, Parser, ValueExt};
use serde_json::Value;

use stovepipe::api::Api;
use stovepipe::handshake::{self, Event};
use stovepipe::login::{Login, Method};
use stovepipe::vault::Vault;
use win::pipe::Listener;

const PIPE: &str = r"\\.\pipe\15BADE76-0E87-422B-A75B-B2049FE5F5F5";
const CONNECT_TIMEOUT: Duration = Duration::from_secs(300);
const ASK: &str = "STOVEPIPE_ASK";
const USAGE: &str = "usage: stovepipe --sign-out | [--sign-in] --game-id <id> [--lang <en>] [--workdir <folder>] <game exe> [game args...]";

struct Options {
    game_id: String,
    lang: String,
    workdir: PathBuf,
    exe: PathBuf,
    args: Vec<OsString>,
}

enum Job {
    Play(Options),
    SignIn(Options),
    SignOut,
}

impl Job {
    fn parse() -> Result<Self> {
        let mut parser = Parser::from_env();
        let mut job: fn(Options) -> Self = Self::Play;
        let mut game_id = None;
        let mut lang = "en".to_string();
        let mut workdir = env::current_dir()?;
        let mut exe = None;
        while let Some(arg) = parser.next()? {
            match arg {
                Arg::Long("sign-in") => job = Self::SignIn,
                Arg::Long("sign-out") => return Ok(Self::SignOut),
                Arg::Long("game-id") => game_id = Some(parser.value()?.string()?),
                Arg::Long("lang") => lang = parser.value()?.string()?,
                Arg::Long("workdir") => workdir = parser.value()?.into(),
                Arg::Value(value) => {
                    exe = Some(value.into());
                    break;
                }
                arg => return Err(arg.unexpected().into()),
            }
        }
        Ok(job(Options {
            game_id: game_id.context(USAGE)?,
            lang,
            workdir,
            exe: exe.context(USAGE)?,
            args: parser.raw_args()?.collect(),
        }))
    }
}

fn main() -> Result<()> {
    match Job::parse()? {
        Job::Play(options) => play(&options),
        Job::SignIn(options) => gui::report(sign_in(&options)),
        Job::SignOut => gui::report(sign_out()),
    }
}

fn play(options: &Options) -> Result<()> {
    let login = login(options)?;
    let remembered = if env::var_os(ASK).is_some() {
        None
    } else {
        remembered(&login)
    };
    let info = match remembered {
        Some(info) => info,
        None => match ask(login)? {
            Some(info) => info,
            None => return Ok(()),
        },
    };
    println!("signed in");

    let listener = Listener::bind(&format!(r"{PIPE}\{}", options.game_id))
        .context("could not create the pipe")?;
    Command::new(&options.exe)
        .args(&options.args)
        .current_dir(&options.workdir)
        .spawn()
        .context("could not start the game")?;
    serve(listener, info)
}

fn sign_in(options: &Options) -> Result<Option<&'static str>> {
    let login = login(options)?;
    if remembered(&login).is_some() {
        return Ok(Some("Already signed in to STOVE"));
    }
    Ok(ask(login)?.map(|_| "Signed in to STOVE"))
}

fn sign_out() -> Result<Option<&'static str>> {
    Ok(Some(if Vault::open()?.forget()? {
        "Signed out of STOVE"
    } else {
        "Already signed out of STOVE"
    }))
}

fn login(options: &Options) -> Result<Login> {
    let vault = Vault::open()?;
    Ok(Login {
        api: Api::new(vault.device()?, &options.lang)?,
        vault,
        game_id: options.game_id.clone(),
    })
}

fn remembered(login: &Login) -> Option<Value> {
    login.resume().unwrap_or_else(|e| {
        eprintln!("could not reuse the last sign in: {e:#}");
        None
    })
}

fn ask(login: Login) -> Result<Option<Value>> {
    let work = move |method, prompt: &Prompt| login.sign_in(method, prompt);
    gui::sign_in("Sign in to STOVE", &Method::ALL, work)
}

fn serve(listener: Listener, info: Value) -> Result<()> {
    let mut pipe = listener
        .accept_within(CONNECT_TIMEOUT)
        .context("the game never opened the pipe")?;
    while let Some(event) = handshake::answer(&mut pipe, &info)? {
        match event {
            Event::Connected => println!("the game has its session"),
            Event::Heartbeat => println!("heartbeat"),
            Event::Unknown(id) => println!("unknown frame {id}"),
        }
    }
    Ok(())
}
