use std::fs::File;
use std::io::{ErrorKind, Read, Write};

use anyhow::{Result, ensure};
use prost::Message;

const MAX_LEN: usize = 16 << 20;

pub struct Framed<const RESERVED: usize>(pub File);

impl<const RESERVED: usize> Framed<RESERVED> {
    pub fn send(&mut self, message: &impl Message) -> Result<()> {
        let payload = message.encode_to_vec();
        let mut frame = u32::try_from(payload.len())?.to_le_bytes().to_vec();
        frame.extend([0; RESERVED]);
        frame.extend(payload);
        self.0.write_all(&frame)?;
        Ok(())
    }

    pub fn receive<M: Message + Default>(&mut self) -> Result<Option<M>> {
        let mut len = [0; 4];
        match self.0.read_exact(&mut len) {
            Err(e) if e.kind() == ErrorKind::UnexpectedEof => return Ok(None),
            read => read?,
        }
        self.0.read_exact(&mut [0; RESERVED])?;
        let len = u32::from_le_bytes(len) as usize;
        ensure!(len <= MAX_LEN, "a frame of {len} bytes is too big");
        let mut payload = vec![0; len];
        self.0.read_exact(&mut payload)?;
        Ok(Some(M::decode(payload.as_slice())?))
    }
}
