use prost::{Enumeration, Message};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Enumeration)]
#[repr(i32)]
pub enum Cmd {
    Init = 1,
    InitDone = 101,
    Login = 301,
    LoginDone = 302,
    SendCode = 307,
    SendCodeDone = 308,
    Country = 344,
    CountryDone = 345,
    Compliance = 348,
    ComplianceDone = 349,
    Firewall = 388,
    FirewallDone = 389,
}

#[derive(Clone, PartialEq, Message)]
pub struct Envelope {
    #[prost(int32, required, tag = "1")]
    pub cmd: i32,
    #[prost(uint64, optional, tag = "3")]
    pub seq: Option<u64>,
    #[prost(uint64, optional, tag = "4")]
    pub answers: Option<u64>,
    #[prost(message, optional, tag = "5")]
    pub init: Option<Init>,
    #[prost(message, optional, tag = "7")]
    pub login: Option<Login>,
    #[prost(message, optional, tag = "8")]
    pub signed_in: Option<SignedIn>,
    #[prost(message, optional, tag = "11")]
    pub send_code: Option<SendCode>,
    #[prost(message, optional, tag = "12")]
    pub code_sent: Option<CodeSent>,
    #[prost(message, optional, tag = "52")]
    pub country: Option<Empty>,
    #[prost(message, optional, tag = "53")]
    pub country_found: Option<Country>,
    #[prost(message, optional, tag = "56")]
    pub compliance: Option<Empty>,
    #[prost(message, optional, tag = "57")]
    pub compliance_found: Option<ComplianceFound>,
    #[prost(message, optional, tag = "93")]
    pub firewall_done: Option<FirewallDone>,
}

impl Envelope {
    pub fn of(cmd: Cmd) -> Self {
        Self {
            cmd: cmd.into(),
            ..Self::default()
        }
    }
}

#[derive(Clone, PartialEq, Message)]
pub struct Empty {}

#[derive(Clone, PartialEq, Message)]
pub struct Init {
    #[prost(uint64, optional, tag = "1")]
    pub game_id: Option<u64>,
    #[prost(string, optional, tag = "2")]
    pub session_id: Option<String>,
    #[prost(uint32, optional, tag = "3")]
    pub language: Option<u32>,
    #[prost(uint32, optional, tag = "4")]
    pub email_channel: Option<u32>,
}

#[derive(Clone, PartialEq, Message)]
pub struct Login {
    #[prost(uint32, optional, tag = "1")]
    pub channel: Option<u32>,
    #[prost(string, optional, tag = "2")]
    pub email: Option<String>,
    #[prost(uint32, optional, tag = "3")]
    pub remembered: Option<u32>,
    #[prost(string, optional, tag = "5")]
    pub code: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Enumeration)]
#[repr(i32)]
pub enum AccountKind {
    Email = 1,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Enumeration)]
#[repr(i32)]
pub enum CodePurpose {
    Login = 2,
}

#[derive(Clone, PartialEq, Message)]
pub struct SendCode {
    #[prost(enumeration = "AccountKind", required, tag = "1")]
    pub kind: i32,
    #[prost(string, required, tag = "2")]
    pub account: String,
    #[prost(enumeration = "CodePurpose", optional, tag = "3")]
    pub purpose: Option<i32>,
}

#[derive(Clone, PartialEq, Message)]
pub struct CodeSent {
    #[prost(uint32, optional, tag = "1")]
    pub result: Option<u32>,
    #[prost(uint32, optional, tag = "3")]
    pub code: Option<u32>,
    #[prost(string, optional, tag = "4")]
    pub message: Option<String>,
    #[prost(string, optional, tag = "6")]
    pub detail: Option<String>,
}

#[derive(Clone, PartialEq, Message)]
pub struct SignedIn {
    #[prost(uint32, optional, tag = "2")]
    pub code: Option<u32>,
    #[prost(string, optional, tag = "3")]
    pub message: Option<String>,
    #[prost(string, optional, tag = "18")]
    pub detail: Option<String>,
    #[prost(string, optional, tag = "21")]
    pub account: Option<String>,
}

#[derive(Clone, PartialEq, Message)]
pub struct Country {
    #[prost(uint32, optional, tag = "2")]
    pub code: Option<u32>,
    #[prost(string, optional, tag = "3")]
    pub message: Option<String>,
    #[prost(string, optional, tag = "6")]
    pub region: Option<String>,
}

#[derive(Clone, PartialEq, Message)]
pub struct ComplianceFound {
    #[prost(uint32, optional, tag = "2")]
    pub code: Option<u32>,
    #[prost(string, optional, tag = "3")]
    pub message: Option<String>,
    #[prost(message, optional, tag = "6")]
    pub result: Option<Compliance>,
}

#[derive(Clone, PartialEq, Message)]
pub struct Compliance {
    #[prost(int32, optional, tag = "1")]
    pub adult_status: Option<i32>,
    #[prost(string, optional, tag = "12")]
    pub region: Option<String>,
}

#[derive(Clone, PartialEq, Message)]
pub struct FirewallDone {
    #[prost(int32, required, tag = "1")]
    pub result: i32,
}
