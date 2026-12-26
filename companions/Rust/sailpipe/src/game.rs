use std::ffi::OsString;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;
use std::time::Duration;

use anyhow::{Context, Result};
use win::mapping::Mapping;
use win::pipe::Listener;
use win::process::Process;

use crate::memory::Memory;
use crate::sail::{self, Branch, ChannelInfo, Launch, User};
use crate::session::Session;

const PIPE: &str = r"\\.\pipe\sail_pipe_";
const CONNECT_TIMEOUT: Duration = Duration::from_secs(300);
const RESTART_TIMEOUT: Duration = Duration::from_secs(30);
const MAPPING_SIZE: usize = 0x1000;
const ENGLISH: u32 = 1033;
const WINDOWS: u32 = 1;
const ZONE: u32 = 10001;
const BRANCH: &str = "1";
const DISTRIBUTE_ID: &str = "0";
const NOT_A_FILE: &str = "the game path is not a file";

pub struct Game {
    pub game_id: u64,
    pub repo_id: u64,
    pub version_id: String,
    pub launcher: PathBuf,
    pub resources: String,
    pub exe: PathBuf,
    pub args: Vec<OsString>,
}

impl Game {
    pub fn play(&self, session: Session, memory: Memory) -> Result<()> {
        let _mapping = Mapping::create(
            &format!("Sail.SharedMemory.{}", self.game_id),
            MAPPING_SIZE,
            &launcher_note(self.game_id, &self.launcher)?,
        )?;
        let name = self.exe.file_name().context(NOT_A_FILE)?.to_string_lossy();
        let mut game = Command::new(&self.exe)
            .args(&self.args)
            .current_dir(self.exe.parent().context(NOT_A_FILE)?)
            .spawn()
            .context("could not start the game")?;
        let first = listen(game.id())?;
        // the game starts itself a second time and that one opens the pipe
        let restarted = Process::child_of(game.id(), &name, RESTART_TIMEOUT)?;
        let listener = match &restarted {
            Some(process) => listen(process.id)?,
            None => first,
        };
        let launch = self.launch(session);
        thread::spawn(move || {
            let served = listener
                .accept_within(CONNECT_TIMEOUT)
                .context("the game never opened the pipe")
                .and_then(|pipe| sail::serve(pipe, launch, || memory.forget().map(drop)));
            if let Err(e) = served {
                eprintln!("{e:#}");
            }
        });
        match restarted {
            Some(process) => process.wait()?,
            None => drop(game.wait()?),
        }
        Ok(())
    }

    fn launch(&self, session: Session) -> Launch {
        let Session {
            account,
            region,
            adult_status,
        } = session;
        Launch {
            game_id: self.game_id,
            user: User {
                open_id: account.openid,
                token: account.token,
                channel: account.channelid,
                zone: ZONE,
                account: account.sealed,
                region,
                refresh_token: String::new(),
                pf: account.pf,
                pf_key: account.pf_key,
            },
            branch: Branch {
                id: BRANCH.into(),
                version_id: self.version_id.clone(),
            },
            distribute_id: DISTRIBUTE_ID.into(),
            language: ENGLISH,
            repo_id: self.repo_id,
            platform: WINDOWS,
            adult_status,
            channel_info: ChannelInfo {},
            resources: self.resources.clone(),
            ..Default::default()
        }
    }
}

fn listen(pid: u32) -> Result<Listener> {
    Listener::bind(&format!("{PIPE}{pid}")).context("could not create the pipe")
}

fn launcher_note(game_id: u64, launcher: &Path) -> Result<Vec<u8>> {
    let mut note = u32::try_from(game_id)?.to_le_bytes().to_vec();
    note.extend([0; 4]);
    let path = launcher.as_os_str().encode_wide().chain([0]);
    note.extend(path.flat_map(u16::to_le_bytes));
    Ok(note)
}
