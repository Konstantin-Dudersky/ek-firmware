mod msg_derive;
mod msg_esp_can;
mod msg_esp_i2c_master;
mod msg_inject_single;
mod msg_plc;

use rsiot::message::{MsgDataBound, MsgKey};
use serde::{Deserialize, Serialize};

pub use {
    msg_derive::MsgDerive, msg_esp_can::MsgEspCan, msg_esp_i2c_master::MsgEspI2cMaster,
    msg_inject_single::MsgInjectSingle, msg_plc::MsgPlc,
};

#[derive(Clone, Debug, Deserialize, MsgKey, PartialEq, Serialize)]
pub enum Msg {
    MsgDerive(MsgDerive),
    MsgEspCan(MsgEspCan),
    MsgEspI2cMaster(MsgEspI2cMaster),
    MsgInjectSingle(MsgInjectSingle),
    MsgPlc(MsgPlc),
}

impl MsgDataBound for Msg {}
