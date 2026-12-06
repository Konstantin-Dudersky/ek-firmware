use ek_firmware_common::EK_IO_RQ_v000200::Obj2000_1;
use rsiot::message::MsgKey;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, MsgKey, PartialEq, Serialize)]
pub enum MsgDerive {
    SetRqState(Obj2000_1),
}
