use rsiot::message::MsgKey;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, MsgKey, PartialEq, Serialize)]
pub enum MsgInjectSingle {
    NvsData(crate::cfg_esp_nvs::NvsData),
}
