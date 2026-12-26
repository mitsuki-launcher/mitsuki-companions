// based on the nadare project: https://github.com/frostlinuxdev/nadare
#![windows_subsystem = "windows"]

use std::env;

use anyhow::{Context, Result};
use gui::Prompt;
use lexopt::{Arg, Parser, ValueExt};

use sailpipe::game::Game;
use sailpipe::login::{Method, SignIn};
use sailpipe::memory::Memory;
use sailpipe::service::Service;
use sailpipe::session::Session;

const ASK: &str = "SAILPIPE_ASK";
const USAGE: &str = "usage: sailpipe --sign-out | [--sign-in] --game-id <id> --repo-id <id> --version-id <version> --launcher <folder> --resources <folder> <game exe> [game args...]";

enum Job {
    Play(Game),
    SignIn(Game),
    SignOut,
}

impl Job {
    fn parse() -> Result<Self> {
        let mut parser = Parser::from_env();
        let mut job: fn(Game) -> Self = Self::Play;
        let mut game_id = None;
        let mut repo_id = None;
        let mut version_id = None;
        let mut launcher = None;
        let mut resources = None;
        let mut exe = None;
        while let Some(arg) = parser.next()? {
            match arg {
                Arg::Long("sign-in") => job = Self::SignIn,
                Arg::Long("sign-out") => return Ok(Self::SignOut),
                Arg::Long("game-id") => game_id = Some(parser.value()?.parse()?),
                Arg::Long("repo-id") => repo_id = Some(parser.value()?.parse()?),
                Arg::Long("version-id") => version_id = Some(parser.value()?.string()?),
                Arg::Long("launcher") => launcher = Some(parser.value()?.into()),
                Arg::Long("resources") => resources = Some(parser.value()?.string()?),
                Arg::Value(value) => {
                    exe = Some(value.into());
                    break;
                }
                arg => return Err(arg.unexpected().into()),
            }
        }
        Ok(job(Game {
            game_id: game_id.context(USAGE)?,
            repo_id: repo_id.context(USAGE)?,
            version_id: version_id.context(USAGE)?,
            launcher: launcher.context(USAGE)?,
            resources: resources.context(USAGE)?,
            exe: exe.context(USAGE)?,
            args: parser.raw_args()?.collect(),
        }))
    }
}

fn main() -> Result<()> {
    match Job::parse()? {
        Job::Play(game) => play(&game),
        Job::SignIn(game) => gui::report(sign_in(&game)),
        Job::SignOut => gui::report(sign_out()),
    }
}

fn play(game: &Game) -> Result<()> {
    let memory = Memory::open()?;
    let login = login(game, memory.clone());
    let remembered = if env::var_os(ASK).is_some() {
        None
    } else {
        remembered(&login)
    };
    let session = match remembered {
        Some(session) => session,
        None => match ask(login)? {
            Some(session) => session,
            None => return Ok(()),
        },
    };
    println!("signed in");
    game.play(session, memory)
}

fn sign_in(game: &Game) -> Result<Option<&'static str>> {
    let login = login(game, Memory::open()?);
    if remembered(&login).is_some() {
        return Ok(Some("Already signed in to Level Infinite"));
    }
    Ok(ask(login)?.map(|_| "Signed in to Level Infinite"))
}

fn sign_out() -> Result<Option<&'static str>> {
    Ok(Some(if Memory::open()?.forget()? {
        "Signed out of Level Infinite"
    } else {
        "Already signed out of Level Infinite"
    }))
}

fn login(game: &Game, memory: Memory) -> SignIn {
    SignIn {
        service: Service {
            launcher: game.launcher.clone(),
            game_id: game.game_id,
        },
        memory,
    }
}

fn remembered(login: &SignIn) -> Option<Session> {
    login.resume().unwrap_or_else(|e| {
        eprintln!("could not reuse the last sign in: {e:#}");
        None
    })
}

fn ask(login: SignIn) -> Result<Option<Session>> {
    let work = move |method, prompt: &Prompt| login.with(method, prompt);
    gui::sign_in("Sign in to Level Infinite", &Method::ALL, work)
}
