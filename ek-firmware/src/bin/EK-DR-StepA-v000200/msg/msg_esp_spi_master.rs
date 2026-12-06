use rsiot::{components::shared_tasks::fieldbus_execution::FieldbusDiag, message::MsgKey};
use serde::{Deserialize, Serialize};

use rsiot_devices::spi::TMC5160A::regs;

#[allow(clippy::upper_case_acronyms)]
#[allow(non_camel_case_types)]
#[derive(Clone, Debug, Deserialize, MsgKey, PartialEq, Serialize)]
pub enum MsgEspSpiMaster {
    Diag(FieldbusDiag),
    GSTAT(regs::GSTAT),
    IOIN(regs::IOIN),
    OFFSET_READ(regs::OFFSET_READ),
    TSTEP(regs::TSTEP),
    XACTUAL(regs::XACTUAL),
    VACTUAL(regs::VACTUAL),
    RAMP_STAT(regs::RAMP_STAT),
    XLATCH(regs::XLATCH),
    DRV_STATUS(regs::DRV_STATUS),
    PWM_SCALE(regs::PWM_SCALE),
    PWM_AUTO(regs::PWM_AUTO),
    LOST_STEPS(regs::LOST_STEPS),
}
