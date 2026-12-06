use rsiot::message::MsgKey;
use rsiot_devices::spi::TMC5160A::regs;
use serde::{Deserialize, Serialize};

#[allow(clippy::upper_case_acronyms)]
#[allow(non_camel_case_types)]
#[derive(Clone, Debug, Deserialize, MsgKey, PartialEq, Serialize)]
pub enum MsgCan {
    GCONF(regs::GCONF),
    GSTAT(regs::GSTAT),
    DRV_CONF(regs::DRV_CONF),
    GLOBALSCALER(regs::GLOBALSCALER),
    IHOLD_IRUN(regs::IHOLD_IRUN),
    TPWMTHRS(regs::TPWMTHRS),
    THIGH(regs::THIGH),
    RAMPMODE(regs::RAMPMODE),
    XACTUAL(regs::XACTUAL),
    VSTART(regs::VSTART),
    A1(regs::A1),
    V1(regs::V1),
    AMAX(regs::AMAX),
    VMAX(regs::VMAX),
    DMAX(regs::DMAX),
    D1(regs::D1),
    VSTOP(regs::VSTOP),
    TZEROWAIT(regs::TZEROWAIT),
    XTARGET(regs::XTARGET),
    VDCMIN(regs::VDCMIN),
    SW_MODE(regs::SW_MODE),
    RAMP_STAT(regs::RAMP_STAT),
    CHOPCONF(regs::CHOPCONF),
    PWMCONF(regs::PWMCONF),
}
