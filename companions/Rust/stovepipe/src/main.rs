#![windows_subsystem = "windows"]

use std::env;
use std::ffi::OsString;
use std::path::PathBuf;
use std::process::Command;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use gui::Prompt;
use lexopt::{Arg, Parser, ValueExt};
use serde_json::Value;

use stovepipe::api::Api;
use stovepipe::handshake::{self, Event};
use stovepipe::login::{Login, Method};
use stovepipe::pipe::Listener;
use stovepipe::region::Region;
use stovepipe::vault::Vault;

const PIPE: &str = r"\\.\pipe\15BADE76-0E87-422B-A75B-B2049FE5F5F5";
const CONNECT_TIMEOUT: Duration = Duration::from_secs(300);
const USAGE: &str = "usage: stovepipe --game-id <id> --nation <IT> --timezone <Europe/Rome> [--lang <en>] [--workdir <folder>] <game exe> [game args...]";

struct Options {
    game_id: String,
    region: Region,
    workdir: PathBuf,
    exe: PathBuf,
    args: Vec<OsString>,
}

impl Options {
    fn parse() -> Result<Self> {
        let mut parser = Parser::from_env();
        let (mut game_id, mut nation, mut timezone) = (None, None, None);
        let mut lang = "en".to_string();
        let mut workdir = env::current_dir()?;
        let mut exe = None;
        while let Some(arg) = parser.next()? {
            match arg {
                Arg::Long("game-id") => game_id = Some(parser.value()?.string()?),
                Arg::Long("nation") => nation = Some(parser.value()?.string()?),
                Arg::Long("timezone") => timezone = Some(parser.value()?.string()?),
                Arg::Long("lang") => lang = parser.value()?.string()?,
                Arg::Long("workdir") => workdir = parser.value()?.into(),
                Arg::Value(value) => {
                    exe = Some(value.into());
                    break;
                }
                arg => return Err(arg.unexpected().into()),
            }
        }
        Ok(Self {
            game_id: game_id.context(USAGE)?,
            region: Region::new(nation.context(USAGE)?, timezone.context(USAGE)?, lang),
            workdir,
            exe: exe.context(USAGE)?,
            args: parser.raw_args()?.collect(),
        })
    }
}

fn main() -> Result<()> {
    let options = Options::parse()?;
    let vault = Vault::open()?;
    let login = Login {
        api: Api::new(options.region, vault.device()?),
        vault,
        game_id: options.game_id.clone(),
    };
    let remembered = login.resume().unwrap_or_else(|e| {
        eprintln!("could not reuse the last sign in: {e:#}");
        None
    });
    let info = match remembered {
        Some(info) => info,
        None => {
            let work = move |method, prompt: &Prompt| login.sign_in(method, prompt);
            match gui::sign_in("Sign in to STOVE", &Method::ALL, work)? {
                Some(info) => info,
                None => return Ok(()),
            }
        }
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

fn serve(listener: Listener, info: Value) -> Result<()> {
    let (connected, on_connect) = mpsc::channel();
    let server = thread::spawn(move || -> Result<()> {
        let mut pipe = listener.accept()?;
        connected.send(())?;
        while let Some(event) = handshake::answer(&mut pipe, &info)? {
            match event {
                Event::Connected => println!("the game has its session"),
                Event::Heartbeat => println!("heartbeat"),
                Event::Unknown(id) => println!("unknown frame {id}"),
            }
        }
        Ok(())
    });
    if let Err(RecvTimeoutError::Timeout) = on_connect.recv_timeout(CONNECT_TIMEOUT) {
        bail!("the game never opened the pipe");
    }
    match server.join() {
        Ok(result) => result,
        Err(_) => bail!("the pipe thread panicked"),
    }
}
