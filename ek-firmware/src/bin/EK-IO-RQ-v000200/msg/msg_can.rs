use canopen_std::{NmtState, objects};
use ek_firmware_common::EK_IO_RQ_v000200::Obj2000_1;
use rsiot::message::MsgKey;
use serde::{Deserialize, Serialize};

#[allow(clippy::upper_case_acronyms)]
#[allow(non_camel_case_types)]
#[derive(Clone, Debug, Deserialize, MsgKey, PartialEq, Serialize)]
pub enum MsgCan {
    SetCanBitrate(u32),
    SetNodeAddress(objects::NodeId),
    SetRqState(Obj2000_1),
    NmtStateChanged(NmtState),
}
