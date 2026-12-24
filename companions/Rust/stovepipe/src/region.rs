use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct Region {
    pub is_default: bool,
    pub nation: String,
    pub regulation: String,
    pub timezone: String,
    pub utc_offset: i32,
    pub lang: String,
}
