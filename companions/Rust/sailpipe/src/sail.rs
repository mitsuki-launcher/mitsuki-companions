use std::fs::File;

use anyhow::Result;
use prost::{Enumeration, Message};

use crate::frame::Framed;

const RESERVED: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Enumeration)]
#[repr(i32)]
enum Cmd {
    Initialize = 100,
    Initialized = 101,
    SwitchAccount = 127,
}

#[derive(Clone, PartialEq, Message)]
struct Envelope {
    #[prost(int32, required, tag = "1")]
    cmd: i32,
    #[prost(message, optional, tag = "2")]
    launch: Option<Launch>,
}

#[derive(Clone, PartialEq, Message)]
pub struct Launch {
    #[prost(uint64, required, tag = "1")]
    pub game_id: u64,
    #[prost(message, required, tag = "2")]
    pub user: User,
    #[prost(message, required, tag = "3")]
    pub branch: Branch,
    #[prost(string, required, tag = "4")]
    pub distribute_id: String,
    #[prost(uint32, required, tag = "5")]
    pub language: u32,
    #[prost(uint64, required, tag = "6")]
    pub repo_id: u64,
    #[prost(uint32, required, tag = "7")]
    pub platform: u32,
    #[prost(bool, required, tag = "10")]
    pub test_env: bool,
    #[prost(int32, required, tag = "11")]
    pub adult_status: i32,
    #[prost(message, required, tag = "12")]
    pub channel_info: ChannelInfo,
    #[prost(string, required, tag = "13")]
    pub http_domain: String,
    #[prost(string, required, tag = "14")]
    pub download_md5: String,
    #[prost(string, required, tag = "15")]
    pub login_session: String,
    #[prost(string, required, tag = "16")]
    pub email: String,
    #[prost(string, required, tag = "17")]
    pub launch_session: String,
    #[prost(string, required, tag = "18")]
    pub platform_version: String,
    #[prost(bool, required, tag = "19")]
    pub debug: bool,
    #[prost(string, required, tag = "20")]
    pub resources: String,
}

#[derive(Clone, PartialEq, Message)]
pub struct User {
    #[prost(string, required, tag = "1")]
    pub open_id: String,
    #[prost(string, required, tag = "2")]
    pub token: String,
    #[prost(uint32, required, tag = "3")]
    pub channel: u32,
    #[prost(uint32, required, tag = "4")]
    pub zone: u32,
    #[prost(string, required, tag = "5")]
    pub account: String,
    #[prost(string, required, tag = "6")]
    pub region: String,
    #[prost(string, required, tag = "7")]
    pub refresh_token: String,
    #[prost(string, required, tag = "8")]
    pub pf: String,
    #[prost(string, required, tag = "9")]
    pub pf_key: String,
}

#[derive(Clone, PartialEq, Message)]
pub struct Branch {
    #[prost(string, required, tag = "1")]
    pub id: String,
    #[prost(string, required, tag = "2")]
    pub version_id: String,
}

#[derive(Clone, PartialEq, Message)]
pub struct ChannelInfo {}

pub fn serve(pipe: File, launch: Launch, switch_account: impl Fn() -> Result<()>) -> Result<()> {
    let mut pipe = Framed::<RESERVED>(pipe);
    pipe.send(&Envelope {
        cmd: Cmd::Initialize.into(),
        launch: Some(launch),
    })?;
    while let Some(message) = pipe.receive::<Envelope>()? {
        match Cmd::try_from(message.cmd) {
            Ok(Cmd::Initialized) => println!("the game has its session"),
            Ok(Cmd::SwitchAccount) => switch_account()?,
            _ => println!("the game sent {}", message.cmd),
        }
    }
    Ok(())
}
