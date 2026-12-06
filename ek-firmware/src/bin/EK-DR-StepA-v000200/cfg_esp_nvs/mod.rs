use rsiot::components::cmp_esp_nvs::*;
use rsiot_devices::spi::TMC5160A::regs;
use serde::{Deserialize, Serialize};

use crate::msg::*;

pub fn cmp() -> Cmp<Msg, NvsData> {
    let config = Config {
        namespace: "data".into(),
        fn_input: |storage: &NvsData, msg| {
            let msg = msg.get_custom_data()?;

            let storage = match msg {
                Msg::MsgCan(msg) => match msg {
                    MsgCan::GCONF(v) => NvsData {
                        GCONF: v,
                        ..*storage
                    },
                    MsgCan::GSTAT(_) => return None,
                    MsgCan::DRV_CONF(v) => NvsData {
                        DRV_CONF: v,
                        ..*storage
                    },
                    MsgCan::GLOBALSCALER(v) => NvsData {
                        GLOBALSCALER: v,
                        ..*storage
                    },
                    MsgCan::IHOLD_IRUN(v) => NvsData {
                        IHOLD_IRUN: v,
                        ..*storage
                    },
                    MsgCan::TPWMTHRS(v) => NvsData {
                        TPWMTHRS: v,
                        ..*storage
                    },
                    MsgCan::THIGH(v) => NvsData {
                        THIGH: v,
                        ..*storage
                    },
                    MsgCan::RAMPMODE(_) => return None,
                    MsgCan::XACTUAL(_) => return None,
                    MsgCan::VSTART(v) => NvsData {
                        VSTART: v,
                        ..*storage
                    },
                    MsgCan::A1(v) => NvsData { A1: v, ..*storage },
                    MsgCan::V1(v) => NvsData { V1: v, ..*storage },
                    MsgCan::AMAX(v) => NvsData {
                        AMAX: v,
                        ..*storage
                    },
                    MsgCan::VMAX(v) => NvsData {
                        VMAX: v,
                        ..*storage
                    },
                    MsgCan::DMAX(v) => NvsData {
                        DMAX: v,
                        ..*storage
                    },
                    MsgCan::D1(v) => NvsData { D1: v, ..*storage },
                    MsgCan::VSTOP(v) => NvsData {
                        VSTOP: v,
                        ..*storage
                    },
                    MsgCan::TZEROWAIT(v) => NvsData {
                        TZEROWAIT: v,
                        ..*storage
                    },
                    MsgCan::XTARGET(_) => return None,
                    MsgCan::VDCMIN(v) => NvsData {
                        VDCMIN: v,
                        ..*storage
                    },
                    MsgCan::SW_MODE(v) => NvsData {
                        SW_MODE: v,
                        ..*storage
                    },
                    MsgCan::RAMP_STAT(_) => return None,
                    MsgCan::CHOPCONF(v) => NvsData {
                        CHOPCONF: v,
                        ..*storage
                    },
                    MsgCan::PWMCONF(v) => NvsData {
                        PWMCONF: v,
                        ..*storage
                    },
                },

                _ => return None,
            };

            Some(storage)
        },
        fn_output: |_| vec![],
    };

    Cmp::new(config)
}

#[allow(non_snake_case)]
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct NvsData {
    pub GCONF: regs::GCONF,
    pub DRV_CONF: regs::DRV_CONF,
    pub GLOBALSCALER: regs::GLOBALSCALER,
    pub IHOLD_IRUN: regs::IHOLD_IRUN,
    pub TPWMTHRS: regs::TPWMTHRS,
    pub THIGH: regs::THIGH,
    pub VSTART: regs::VSTART,
    pub A1: regs::A1,
    pub V1: regs::V1,
    pub AMAX: regs::AMAX,
    pub VMAX: regs::VMAX,
    pub DMAX: regs::DMAX,
    pub D1: regs::D1,
    pub VSTOP: regs::VSTOP,
    pub TZEROWAIT: regs::TZEROWAIT,
    pub VDCMIN: regs::VDCMIN,
    pub SW_MODE: regs::SW_MODE,
    pub CHOPCONF: regs::CHOPCONF,
    pub PWMCONF: regs::PWMCONF,
}
