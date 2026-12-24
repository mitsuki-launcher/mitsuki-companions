use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::time::Duration;

use anyhow::{Result, anyhow, bail};
use eframe::egui::{Context, TextureHandle};

use crate::qr;

pub(crate) enum Message {
    Busy(String),
    Ask {
        text: String,
        action: String,
    },
    Enter {
        text: String,
        action: String,
        value: String,
    },
    Scan {
        text: String,
        code: TextureHandle,
    },
}

pub struct Prompt {
    pub(crate) ctx: Context,
    pub(crate) messages: Sender<Message>,
    pub(crate) answers: Receiver<String>,
}

impl Prompt {
    pub fn busy(&self, text: impl Into<String>) -> Result<()> {
        self.show(Message::Busy(text.into()))
    }

    pub fn ask(&self, text: impl Into<String>, action: impl Into<String>) -> Result<()> {
        self.answer(Message::Ask {
            text: text.into(),
            action: action.into(),
        })?;
        Ok(())
    }

    pub fn enter(&self, text: impl Into<String>, action: impl Into<String>) -> Result<String> {
        self.answer(Message::Enter {
            text: text.into(),
            action: action.into(),
            value: String::new(),
        })
    }

    pub fn scan(&self, text: impl Into<String>, link: &str) -> Result<()> {
        self.show(Message::Scan {
            text: text.into(),
            code: qr::texture(&self.ctx, link)?,
        })
    }

    pub fn pause(&self, time: Duration) -> Result<()> {
        match self.answers.recv_timeout(time) {
            Err(RecvTimeoutError::Disconnected) => bail!(cancelled()),
            _ => Ok(()),
        }
    }

    fn answer(&self, question: Message) -> Result<String> {
        while self.answers.try_recv().is_ok() {}
        self.show(question)?;
        self.answers.recv().map_err(|_| cancelled())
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
