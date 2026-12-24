use std::io::{Read, Write};

use aes::Aes256;
use aes::cipher::block_padding::Pkcs7;
use aes::cipher::{BlockEncryptMut, KeyIvInit};
use anyhow::{Context, Result, ensure};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use cbc::Encryptor;
use rand_core::{OsRng, RngCore};
use rsa::pkcs1::DecodeRsaPublicKey;
use rsa::pkcs8::DecodePublicKey;
use rsa::{Pkcs1v15Encrypt, RsaPublicKey};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::frame::Frame;

const HELLO: u16 = 1000;
const HEARTBEAT: u16 = 1001;
const SESSION_KEY: u16 = 2000;
const SESSION_INFO: u16 = 2001;

pub enum Event {
    Connected,
    Heartbeat,
    Unknown(u16),
}

#[derive(Deserialize)]
struct Hello {
    value: HelloValue,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct HelloValue {
    public_key: String,
}

pub fn answer(pipe: &mut (impl Read + Write), info: &Value) -> Result<Option<Event>> {
    let Some(frame) = Frame::read(pipe)? else {
        return Ok(None);
    };
    let event = match frame.id {
        HELLO => {
            let hello: Hello = serde_json::from_slice(&frame.payload)?;
            let key = session_key();
            success(SESSION_KEY, seal_key(&hello.value.public_key, &key)?).write(pipe)?;
            success(SESSION_INFO, seal_info(&key, info)?).write(pipe)?;
            Event::Connected
        }
        HEARTBEAT => Event::Heartbeat,
        id => Event::Unknown(id),
    };
    Ok(Some(event))
}

fn success(id: u16, value: String) -> Frame {
    let payload = json!({ "code": 0, "message": "Success", "value": value });
    Frame {
        id,
        payload: payload.to_string().into_bytes(),
    }
}

fn session_key() -> String {
    let mut bytes = [0; 16];
    OsRng.fill_bytes(&mut bytes);
    hex::encode(bytes)
}

fn seal_key(public_key: &str, key: &str) -> Result<String> {
    let der = STANDARD.decode(public_key)?;
    let public_key = RsaPublicKey::from_public_key_der(&der)
        .or_else(|_| RsaPublicKey::from_pkcs1_der(&der))
        .context("unreadable public key")?;
    let plain = json!({ "aesKey": key }).to_string();
    let sealed = public_key.encrypt(&mut OsRng, Pkcs1v15Encrypt, plain.as_bytes())?;
    Ok(STANDARD.encode(sealed))
}

fn seal_info(key: &str, info: &Value) -> Result<String> {
    let key = key.as_bytes();
    ensure!(key.len() == 32, "session key has to be 32 bytes");
    let sealed = Encryptor::<Aes256>::new_from_slices(key, &key[..16])?
        .encrypt_padded_vec_mut::<Pkcs7>(info.to_string().as_bytes());
    Ok(hex::encode_upper(sealed))
}
