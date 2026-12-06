use std::time::Duration;

use canopen_std::{MsgIn, MsgOut};
use esp_idf_svc::hal::{can::CAN, gpio::AnyIOPin};
use rsiot::{
    components::{cmp_esp_can::*, shared_tasks::ConfigCANopenNode},
    components_config::can_general::{CanFrame, CanSettings},
};

use crate::Stg;
use crate::msg::*;

pub fn cmp(
    stg: Stg,
    can: CAN<'static>,
    pin_can_tx: AnyIOPin<'static>,
    pin_can_rx: AnyIOPin<'static>,
) -> Cmp<Msg, impl Fn(&Msg) -> anyhow::Result<Option<Vec<CanFrame>>>>
where
{
    let config = Config {
        can,
        pin_tx: pin_can_tx,
        pin_rx: pin_can_rx,
        can_settings: CanSettings {
            bitrate: ek_firmware::constants::CAN_BITRATE,
            ..CanSettings::default()
        },
        fn_input: move |_msg: &Msg| Ok(Some(vec![])),
        fn_output: |_frame| Ok(Some(vec![])),
        period: Duration::from_millis(1_000),
        filters: vec![],
        canopen_node: Some(ConfigCANopenNode {
            fn_input: canopen_fn_input,
            fn_output: canopen_fn_output,
            node_id: stg.module_address,
            eds_file: include_str!(
                "/mnt/data/projects/ek_modules_eds_dbc/EDS/EK-DR-StepA-v0.2.0.eds"
            ),
            objects: vec![],
        }),
    };

    Cmp::new(config)
}

fn canopen_fn_input(msg: &Msg) -> anyhow::Result<Option<Vec<canopen_std::MsgIn>>> {
    let msgs_in = match msg {
        Msg::MsgEspSpiMaster(msg) => match msg {
            MsgEspSpiMaster::GSTAT(v) => vec![MsgIn::ObjectDictWrite {
                index: 0x2001,
                subindex: 0,
                value: canopen_std::types::Value::Unsigned8(v.into()),
            }],

            MsgEspSpiMaster::IOIN(v) => vec![MsgIn::ObjectDictWrite {
                index: 0x2004,
                subindex: 0,
                value: canopen_std::types::Value::Unsigned32(v.into()),
            }],

            MsgEspSpiMaster::OFFSET_READ(v) => vec![MsgIn::ObjectDictWrite {
                index: 0x200C,
                subindex: 0,
                value: canopen_std::types::Value::Unsigned16(v.into()),
            }],

            MsgEspSpiMaster::TSTEP(v) => vec![MsgIn::ObjectDictWrite {
                index: 0x2012,
                subindex: 0,
                value: canopen_std::types::Value::Unsigned32(v.into()),
            }],

            MsgEspSpiMaster::XACTUAL(v) => vec![MsgIn::ObjectDictWrite {
                index: 0x2021,
                subindex: 0,
                value: canopen_std::types::Value::Integer32(v.into()),
            }],

            MsgEspSpiMaster::VACTUAL(v) => vec![MsgIn::ObjectDictWrite {
                index: 0x2022,
                subindex: 0,
                value: canopen_std::types::Value::Integer32(v.into()),
            }],

            MsgEspSpiMaster::RAMP_STAT(v) => vec![MsgIn::ObjectDictWrite {
                index: 0x2035,
                subindex: 0,
                value: canopen_std::types::Value::Unsigned16(v.into()),
            }],

            MsgEspSpiMaster::XLATCH(v) => vec![MsgIn::ObjectDictWrite {
                index: 0x2036,
                subindex: 0,
                value: canopen_std::types::Value::Unsigned32(v.into()),
            }],

            MsgEspSpiMaster::DRV_STATUS(v) => vec![MsgIn::ObjectDictWrite {
                index: 0x206F,
                subindex: 0,
                value: canopen_std::types::Value::Unsigned32(v.into()),
            }],

            MsgEspSpiMaster::PWM_SCALE(v) => vec![MsgIn::ObjectDictWrite {
                index: 0x2071,
                subindex: 0,
                value: canopen_std::types::Value::Unsigned32(v.into()),
            }],

            MsgEspSpiMaster::PWM_AUTO(v) => vec![MsgIn::ObjectDictWrite {
                index: 0x2072,
                subindex: 0,
                value: canopen_std::types::Value::Unsigned32(v.into()),
            }],

            MsgEspSpiMaster::LOST_STEPS(v) => vec![MsgIn::ObjectDictWrite {
                index: 0x2073,
                subindex: 0,
                value: canopen_std::types::Value::Unsigned32(v.into()),
            }],

            _ => return Ok(None),
        },

        Msg::MsgInjectSingle(MsgInjectSingle::NvsData(v)) => {
            vec![
                MsgIn::ObjectDictWrite {
                    index: 0x2000,
                    subindex: 0,
                    value: canopen_std::types::Value::Unsigned32(v.GCONF.into()),
                },
                MsgIn::ObjectDictWrite {
                    index: 0x200A,
                    subindex: 0,
                    value: canopen_std::types::Value::Unsigned32(v.DRV_CONF.into()),
                },
                MsgIn::ObjectDictWrite {
                    index: 0x200B,
                    subindex: 0,
                    value: canopen_std::types::Value::Unsigned8(v.GLOBALSCALER.into()),
                },
                MsgIn::ObjectDictWrite {
                    index: 0x2010,
                    subindex: 0,
                    value: canopen_std::types::Value::Unsigned32(v.IHOLD_IRUN.into()),
                },
                MsgIn::ObjectDictWrite {
                    index: 0x2013,
                    subindex: 0,
                    value: canopen_std::types::Value::Unsigned32(v.TPWMTHRS.into()),
                },
                MsgIn::ObjectDictWrite {
                    index: 0x2015,
                    subindex: 0,
                    value: canopen_std::types::Value::Unsigned32(v.THIGH.into()),
                },
                MsgIn::ObjectDictWrite {
                    index: 0x2023,
                    subindex: 0,
                    value: canopen_std::types::Value::Unsigned32(v.VSTART.into()),
                },
                MsgIn::ObjectDictWrite {
                    index: 0x2024,
                    subindex: 0,
                    value: canopen_std::types::Value::Unsigned16(v.A1.into()),
                },
                MsgIn::ObjectDictWrite {
                    index: 0x2025,
                    subindex: 0,
                    value: canopen_std::types::Value::Unsigned32(v.V1.into()),
                },
                MsgIn::ObjectDictWrite {
                    index: 0x2026,
                    subindex: 0,
                    value: canopen_std::types::Value::Unsigned16(v.AMAX.into()),
                },
                MsgIn::ObjectDictWrite {
                    index: 0x2027,
                    subindex: 0,
                    value: canopen_std::types::Value::Unsigned32(v.VMAX.into()),
                },
                MsgIn::ObjectDictWrite {
                    index: 0x2028,
                    subindex: 0,
                    value: canopen_std::types::Value::Unsigned16(v.DMAX.into()),
                },
                MsgIn::ObjectDictWrite {
                    index: 0x202A,
                    subindex: 0,
                    value: canopen_std::types::Value::Unsigned16(v.D1.into()),
                },
                MsgIn::ObjectDictWrite {
                    index: 0x202B,
                    subindex: 0,
                    value: canopen_std::types::Value::Unsigned32(v.VSTOP.into()),
                },
                MsgIn::ObjectDictWrite {
                    index: 0x202C,
                    subindex: 0,
                    value: canopen_std::types::Value::Unsigned16(v.TZEROWAIT.into()),
                },
                MsgIn::ObjectDictWrite {
                    index: 0x2033,
                    subindex: 0,
                    value: canopen_std::types::Value::Unsigned32(v.VDCMIN.into()),
                },
                MsgIn::ObjectDictWrite {
                    index: 0x2034,
                    subindex: 0,
                    value: canopen_std::types::Value::Unsigned16(v.SW_MODE.into()),
                },
                MsgIn::ObjectDictWrite {
                    index: 0x206C,
                    subindex: 0,
                    value: canopen_std::types::Value::Unsigned32(v.CHOPCONF.into()),
                },
                MsgIn::ObjectDictWrite {
                    index: 0x2070,
                    subindex: 0,
                    value: canopen_std::types::Value::Unsigned32(v.PWMCONF.into()),
                },
            ]
        }

        _ => return Ok(None),
    };

    Ok(Some(msgs_in))
}

fn canopen_fn_output(msg_out: &MsgOut) -> anyhow::Result<Option<Vec<Msg>>> {
    let msg = match msg_out {
        MsgOut::FrameToBus { .. } => return Ok(None),
        MsgOut::NmtStateChanged(..) => return Ok(None),
        MsgOut::SyncReceived { .. } => return Ok(None),

        MsgOut::ObjectChanged {
            index,
            subindex,
            value,
        } => match (index, subindex) {
            (0x2000, 0) => {
                // GCONF
                let value = value.get_unsigned32()?;
                MsgCan::GCONF(value.into())
            }

            (0x2001, 0) => {
                // GSTAT
                let value = value.get_unsigned8()?;
                MsgCan::GSTAT(value.into())
            }

            (0x200A, 0) => {
                // DRV_CONF
                let value = value.get_unsigned32()?;
                MsgCan::DRV_CONF(value.into())
            }

            (0x200B, 0) => {
                // GLOBALSCALER
                let value = value.get_unsigned8()?;
                MsgCan::GLOBALSCALER(value.into())
            }

            (0x2010, 0) => {
                // IHOLD_IRUN
                let value = value.get_unsigned32()?;
                MsgCan::IHOLD_IRUN(value.into())
            }

            (0x2013, 0) => {
                // TPWMTHRS
                let value = value.get_unsigned32()?;
                MsgCan::TPWMTHRS(value.into())
            }

            (0x2015, 0) => {
                // THIGH
                let value = value.get_unsigned32()?;
                MsgCan::THIGH(value.into())
            }

            (0x2020, 0) => {
                // RAMPMODE
                let value = value.get_unsigned8()?;
                MsgCan::RAMPMODE(value.into())
            }

            (0x2021, 0) => {
                // XACTUAL
                let value = value.get_integer32()?;
                MsgCan::XACTUAL(value.into())
            }

            (0x2023, 0) => {
                // VSTART
                let value = value.get_unsigned32()?;
                MsgCan::VSTART(value.into())
            }

            (0x2024, 0) => {
                // A1
                let value = value.get_unsigned16()?;
                MsgCan::A1(value.into())
            }

            (0x2025, 0) => {
                // V1
                let value = value.get_unsigned32()?;
                MsgCan::V1(value.into())
            }

            (0x2026, 0) => {
                // AMAX
                let value = value.get_unsigned16()?;
                MsgCan::AMAX(value.into())
            }

            (0x2027, 0) => {
                // VMAX
                let value = value.get_unsigned32()?;
                MsgCan::VMAX(value.into())
            }

            (0x2028, 0) => {
                // DMAX
                let value = value.get_unsigned16()?;
                MsgCan::DMAX(value.into())
            }

            (0x202A, 0) => {
                // D1
                let value = value.get_unsigned16()?;
                MsgCan::D1(value.into())
            }

            (0x202B, 0) => {
                // VSTOP
                let value = value.get_unsigned32()?;
                MsgCan::VSTOP(value.into())
            }

            (0x202C, 0) => {
                // TZEROWAIT
                let value = value.get_unsigned16()?;
                MsgCan::TZEROWAIT(value.into())
            }

            (0x202D, 0) => {
                // XTARGET
                let value = value.get_integer32()?;
                MsgCan::XTARGET(value.into())
            }

            (0x2033, 0) => {
                // VDCMIN
                let value = value.get_unsigned32()?;
                MsgCan::VDCMIN(value.into())
            }

            (0x2034, 0) => {
                // VDCMIN
                let value = value.get_unsigned16()?;
                MsgCan::SW_MODE(value.into())
            }

            (0x2035, 0) => {
                // RAMP_STAT
                let value = value.get_unsigned16()?;
                MsgCan::RAMP_STAT(value.into())
            }

            (0x206C, 0) => {
                // CHOPCONF
                let value = value.get_unsigned32()?;
                MsgCan::CHOPCONF(value.into())
            }

            (0x2070, 0) => {
                // PWMCONF
                let value = value.get_unsigned32()?;
                MsgCan::PWMCONF(value.into())
            }

            _ => return Ok(None),
        },
        MsgOut::SdoClientReadResponse { .. } => return Ok(None),
        MsgOut::HeartbeatMonitor { .. } => return Ok(None),
    };
    Ok(Some(
        vec![msg].into_iter().map(Msg::MsgCan).collect::<Vec<_>>(),
    ))
}
