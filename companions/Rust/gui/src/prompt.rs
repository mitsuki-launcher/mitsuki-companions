use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::time::Duration;

use anyhow::{Result, anyhow, bail};
use eframe::egui::{Context, TextureHandle};

use crate::qr;

pub(crate) enum Message {
    Busy(String),
    Ask { text: String, action: String },
    Scan { text: String, code: TextureHandle },
}

pub struct Prompt {
    pub(crate) ctx: Context,
    pub(crate) messages: Sender<Message>,
    pub(crate) clicks: Receiver<()>,
}

impl Prompt {
    pub fn busy(&self, text: impl Into<String>) -> Result<()> {
        self.show(Message::Busy(text.into()))
    }

    pub fn ask(&self, text: impl Into<String>, action: impl Into<String>) -> Result<()> {
        while self.clicks.try_recv().is_ok() {}
        self.show(Message::Ask {
            text: text.into(),
            action: action.into(),
        })?;
        self.clicks.recv().map_err(|_| cancelled())
    }

    pub fn scan(&self, text: impl Into<String>, link: &str) -> Result<()> {
        self.show(Message::Scan {
            text: text.into(),
            code: qr::texture(&self.ctx, link)?,
        })
    }

    pub fn pause(&self, time: Duration) -> Result<()> {
        match self.clicks.recv_timeout(time) {
            Err(RecvTimeoutError::Disconnected) => bail!(cancelled()),
            _ => Ok(()),
        }
    }

    fn show(&self, message: Message) -> Result<()> {
        self.messages.send(message).map_err(|_| cancelled())?;
        self.ctx.request_repaint();
        Ok(())
    }
}

fn cancelled() -> anyhow::Error {
    anyhow!("cancelled")
}
