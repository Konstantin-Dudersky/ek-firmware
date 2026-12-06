use rsiot::{components::shared_tasks::fieldbus_execution::FieldbusDiag, message::MsgKey};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, MsgKey, PartialEq, Serialize)]
pub enum MsgEspI2cMaster {
    MCF8329A(rsiot_devices::i2c::MCF8329A::OutputData),
    Diag(FieldbusDiag),
}
