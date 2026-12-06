mod msg_esp_can;
mod msg_esp_i2c_master;

use rsiot::message::{MsgDataBound, MsgKey};
use serde::{Deserialize, Serialize};

pub use {msg_esp_can::MsgEspCan, msg_esp_i2c_master::MsgEspI2cMaster};

#[derive(Clone, Debug, Deserialize, MsgKey, PartialEq, Serialize)]
pub enum Msg {
    MsgEspCan(MsgEspCan),
    MsgEspI2cMaster(MsgEspI2cMaster),
}

impl MsgDataBound for Msg {}
