use rsiot::{components::shared_tasks::fieldbus_execution::FieldbusDiag, message::MsgKey};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, MsgKey, PartialEq, Serialize)]
pub enum MsgEspI2cMaster {
    Mlx90614Ch0(rsiot_devices::i2c::MLX90614::OutputData),
    Mlx90614Ch1(rsiot_devices::i2c::MLX90614::OutputData),
    Diag(FieldbusDiag),
}
