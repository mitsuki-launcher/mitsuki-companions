use std::io::{ErrorKind, Read, Write};

use anyhow::{Context, Result};

const HEADER: usize = 4;

pub struct Frame {
    pub id: u16,
    pub payload: Vec<u8>,
}

impl Frame {
    pub fn read(from: &mut impl Read) -> Result<Option<Self>> {
        let mut header = [0; HEADER];
        match from.read_exact(&mut header) {
            Err(e) if e.kind() == ErrorKind::UnexpectedEof => return Ok(None),
            read => read?,
        }
        let [len_low, len_high, id_low, id_high] = header;
        let len = usize::from(u16::from_le_bytes([len_low, len_high]))
            .checked_sub(HEADER)
            .context("frame shorter than its header")?;
        let mut payload = vec![0; len];
        from.read_exact(&mut payload)?;
        Ok(Some(Self {
            id: u16::from_le_bytes([id_low, id_high]),
            payload,
        }))
    }

    pub fn write(&self, to: &mut impl Write) -> Result<()> {
        let len = u16::try_from(self.payload.len() + HEADER).context("frame too big")?;
        let mut bytes = Vec::with_capacity(len.into());
        bytes.extend(len.to_le_bytes());
        bytes.extend(self.id.to_le_bytes());
        bytes.extend(&self.payload);
        to.write_all(&bytes)?;
        Ok(())
    }
}
