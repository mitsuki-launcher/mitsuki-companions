use anyhow::{Context, Result};
use serde::Deserialize;
use serde_json::Value;

pub struct Session {
    pub account: Account,
    pub region: String,
    pub adult_status: i32,
}

#[derive(Deserialize)]
pub struct Account {
    pub openid: String,
    pub token: String,
    pub channelid: u32,
    pub pf: String,
    pub pf_key: String,
    #[serde(skip)]
    pub sealed: String,
}

impl Account {
    pub fn parse(text: &str) -> Result<Self> {
        let mut fields: Value = serde_json::from_str(text).context("unreadable account")?;
        // the game refuses the account when this one is filled
        fields["bind_list"] = "".into();
        let sealed = fields.to_string();
        Ok(Self {
            sealed,
            ..Self::deserialize(fields).context("unexpected account")?
        })
    }
}
