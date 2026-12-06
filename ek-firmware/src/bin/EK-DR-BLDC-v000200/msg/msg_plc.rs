use rsiot::message::MsgKey;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, MsgKey, PartialEq, Serialize)]
pub enum MsgPlc {
    PlcOutput(crate::cfg_plc::fb_main::Q),
}
