use std::mem;

use serde::Serialize;
use windows_sys::Win32::System::SystemServices::TIME_ZONE_ID_DAYLIGHT;
use windows_sys::Win32::System::Time::{GetTimeZoneInformation, TIME_ZONE_INFORMATION};

#[derive(Clone, Serialize)]
pub struct Region {
    pub is_default: bool,
    pub nation: String,
    pub regulation: &'static str,
    pub timezone: String,
    pub utc_offset: i32,
    pub lang: String,
}

impl Region {
    pub fn new(nation: String, timezone: String, lang: String) -> Self {
        Self {
            is_default: false,
            nation,
            regulation: "ETC",
            timezone,
            utc_offset: utc_offset(),
            lang,
        }
    }
}

fn utc_offset() -> i32 {
    let mut zone: TIME_ZONE_INFORMATION = unsafe { mem::zeroed() };
    let seasonal = match unsafe { GetTimeZoneInformation(&mut zone) } {
        TIME_ZONE_ID_DAYLIGHT => zone.DaylightBias,
        _ => zone.StandardBias,
    };
    -(zone.Bias + seasonal)
}
