use rsiot::{components::shared_tasks::fieldbus_execution::FieldbusDiag, message::MsgKey};
use serde::{Deserialize, Serialize};

#[allow(clippy::upper_case_acronyms)]
#[allow(non_camel_case_types)]
#[derive(Clone, Debug, Deserialize, MsgKey, PartialEq, Serialize)]
pub enum MsgI2cMaster {
    Diag(FieldbusDiag),
}
