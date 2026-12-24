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
const USAGE: &str = "usage: sailpipe --game-id <id> --repo-id <id> --version-id <version> --launcher <folder> --resources <folder> <game exe> [game args...]";

fn options() -> Result<Game> {
    let mut parser = Parser::from_env();
    let mut game_id = None;
    let mut repo_id = None;
    let mut version_id = None;
    let mut launcher = None;
    let mut resources = None;
    let mut exe = None;
    while let Some(arg) = parser.next()? {
        match arg {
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
    Ok(Game {
        game_id: game_id.context(USAGE)?,
        repo_id: repo_id.context(USAGE)?,
        version_id: version_id.context(USAGE)?,
        launcher: launcher.context(USAGE)?,
        resources: resources.context(USAGE)?,
        exe: exe.context(USAGE)?,
        args: parser.raw_args()?.collect(),
    })
}

fn main() -> Result<()> {
    let game = options()?;
    let memory = Memory::open()?;
    let Some(session) = sign_in(&game, memory.clone())? else {
        return Ok(());
    };
    println!("signed in");
    game.play(session, memory)
}

fn sign_in(game: &Game, memory: Memory) -> Result<Option<Session>> {
    let sign_in = SignIn {
        service: Service {
            launcher: game.launcher.clone(),
            game_id: game.game_id,
        },
        memory,
    };
    if env::var_os(ASK).is_none() {
        match sign_in.resume() {
            Ok(Some(session)) => return Ok(Some(session)),
            Ok(None) => {}
            Err(e) => eprintln!("could not reuse the last sign in: {e:#}"),
        }
    }
    let work = move |method, prompt: &Prompt| sign_in.with(method, prompt);
    gui::sign_in("Sign in to Level Infinite", &Method::ALL, work)
}
