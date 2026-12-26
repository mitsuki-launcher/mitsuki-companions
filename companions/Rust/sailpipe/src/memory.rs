use std::env;
use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;

use anyhow::{Context, Result};

#[derive(Clone)]
pub struct Memory(PathBuf);

impl Memory {
    pub fn open() -> Result<Self> {
        let data = env::var_os("LOCALAPPDATA").context("LOCALAPPDATA is not set")?;
        let folder = PathBuf::from(data).join("sailpipe");
        fs::create_dir_all(&folder)?;
        Ok(Self(folder.join("channel")))
    }

    pub fn channel(&self) -> Result<Option<u32>> {
        match fs::read_to_string(&self.0) {
            Ok(channel) => Ok(Some(channel.trim().parse()?)),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    pub fn remember(&self, channel: u32) -> Result<()> {
        Ok(fs::write(&self.0, channel.to_string())?)
    }

    pub fn forget(&self) -> Result<bool> {
        match fs::remove_file(&self.0) {
            Ok(()) => Ok(true),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(false),
            Err(e) => Err(e.into()),
        }
    }
}
