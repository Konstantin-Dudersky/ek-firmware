mod msg_can;
mod msg_derive;
mod msg_i2c_master;
mod msg_inject_single;

use rsiot::message::{MsgDataBound, MsgKey};
use serde::{Deserialize, Serialize};

pub use {
    msg_can::MsgCan, msg_derive::MsgDerive, msg_i2c_master::MsgI2cMaster,
    msg_inject_single::MsgInjectSingle,
};

#[allow(clippy::enum_variant_names)]
#[derive(Clone, Debug, Deserialize, MsgKey, PartialEq, Serialize)]
pub enum Msg {
    MsgInjectSingle(MsgInjectSingle),
    MsgDerive(MsgDerive),
    MsgCan(MsgCan),
    MsgI2cMaster(MsgI2cMaster),
}

impl MsgDataBound for Msg {}
