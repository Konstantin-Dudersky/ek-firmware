use std::time::Duration;

use anyhow::bail;
use ek_firmware::can_msg;
use embedded_can::Frame;
use esp_idf_svc::hal::{can::CAN, gpio::AnyIOPin};
use rsiot::{
    components::{cmp_esp_can::*, shared_tasks::ConfigCANopenNode},
    components_config::can_general::{CanFilter, CanFrame, CanSettings, CanSettingsBitrate},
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
            bitrate: CanSettingsBitrate::Standard {
                bitrate: 500_000,
                sample_point: None,
            },
            ..CanSettings::default()
        },
        fn_input: move |msg: &Msg| {
            let frames = match msg {
                Msg::MsgDerive(msg) => match msg {
                    MsgDerive::AllData {
                        module_error: _,
                        ads1115_0_init_completed,
                        ads1115_0_response_err_count,
                        tmp75_init_completed,
                        tmp75_response_err_count,
                        ch0_voltage,
                        ch0_temperature,
                        ch0_out_of_range,
                        ch1_voltage,
                        ch1_temperature,
                        ch1_out_of_range,
                        pcb_temperature,
                    } => {
                        let msg_ch0 = can_msg::EkIoAitChannelStatus::new(
                            stg.module_address,
                            0,
                            can_msg::EkIoAitChannelStatusTcType::K,
                            ch0_temperature.unwrap_or_default() as f32,
                            *ch0_voltage as f32,
                            *pcb_temperature as f32,
                            *ch0_out_of_range,
                        )?;
                        let frame_ch0 = CanFrame::Normal {
                            id: msg_ch0.id().into(),
                            data: msg_ch0.data().into(),
                        };

                        let msg_ch1 = can_msg::EkIoAitChannelStatus::new(
                            stg.module_address,
                            1,
                            can_msg::EkIoAitChannelStatusTcType::K,
                            ch1_temperature.unwrap_or_default() as f32,
                            *ch1_voltage as f32,
                            *pcb_temperature as f32,
                            *ch1_out_of_range,
                        )?;
                        let frame_ch1 = CanFrame::Normal {
                            id: msg_ch1.id().into(),
                            data: msg_ch1.data().into(),
                        };

                        let msg_status = can_msg::EkIoAitModuleStatus::new(
                            stg.module_address,
                            *ads1115_0_init_completed,
                            false,
                            false,
                            false,
                            *tmp75_init_completed,
                            false,
                            (ads1115_0_response_err_count % 16) as u8,
                            (tmp75_response_err_count % 16) as u8,
                        )?;
                        let frame_status = CanFrame::Normal {
                            id: msg_status.id().into(),
                            data: msg_status.data().into(),
                        };

                        vec![frame_ch0, frame_ch1, frame_status]
                    }
                },

                Msg::MsgInjectSingle(msg) => match msg {
                    MsgInjectSingle::Started(()) => {
                        let msg = can_msg::EkModuleStarted::new(
                            0,
                            can_msg::EkModuleStartedModuleType::EkioAit,
                        )?;
                        let frame = CanFrame::Normal {
                            id: msg.id().into(),
                            data: msg.data().into(),
                        };
                        vec![frame]
                    }
                },

                _ => return Ok(None),
            };
            Ok(Some(frames))
        },
        fn_output: |_| Ok(None),
        period: Duration::from_millis(1_000),
        filters: vec![],
        canopen_node: Some(ConfigCANopenNode {
            fn_input: canopen_fn_input,
            fn_output: |msg_out| Ok(None),
            node_id: 0x02,
            eds_file: "",
            objects: vec![
                canopen_std::objects::ProducerHeartbeatTime {
                    heartbeat_time: Duration::from_millis(5000),
                }
                .into(),
                canopen_std::types::ObjectVar {
                    index: 0x2080,
                    name: "ISD_CONFIG".into(),
                    access_type: canopen_std::types::AccessType::Ro,
                    pdo_mapping: false,
                    value: canopen_std::types::Value::Unsigned32(0),
                }
                .into(),
                canopen_std::types::ObjectVar {
                    index: 0x2082,
                    name: "REV_DRIVE_CONFIG".into(),
                    access_type: canopen_std::types::AccessType::Ro,
                    pdo_mapping: false,
                    value: canopen_std::types::Value::Unsigned32(0),
                }
                .into(),
                canopen_std::types::ObjectVar {
                    index: 0x20E0,
                    name: "GATE_DRIVER_FAULT_STATUS".into(),
                    access_type: canopen_std::types::AccessType::Ro,
                    pdo_mapping: false,
                    value: canopen_std::types::Value::Unsigned32(0),
                }
                .into(),
                canopen_std::types::ObjectVar {
                    index: 0x20E8,
                    name: "ALGO_STATUS_MPET".into(),
                    access_type: canopen_std::types::AccessType::Ro,
                    pdo_mapping: false,
                    value: canopen_std::types::Value::Unsigned32(0),
                }
                .into(),
                canopen_std::types::ObjectVar {
                    index: 0x20E2,
                    name: "CONTROLLER_FAULT_STATUS".into(),
                    access_type: canopen_std::types::AccessType::Ro,
                    pdo_mapping: false,
                    value: canopen_std::types::Value::Unsigned32(0),
                }
                .into(),
                canopen_std::types::ObjectVar {
                    index: 0x2196,
                    name: "ALGORITHM_STATE".into(),
                    access_type: canopen_std::types::AccessType::Ro,
                    pdo_mapping: false,
                    value: canopen_std::types::Value::Unsigned16(0),
                }
                .into(),
                canopen_std::types::ObjectVar {
                    index: 0x245C,
                    name: "VM_VOLTAGE".into(),
                    access_type: canopen_std::types::AccessType::Ro,
                    pdo_mapping: false,
                    value: canopen_std::types::Value::Real32(0.0),
                }
                .into(),
            ],
        }),
    };

    Cmp::new(config)
}

fn canopen_fn_input(msg: &Msg) -> anyhow::Result<Option<Vec<canopen_std::MsgIn>>> {
    let msgs_in = match msg {
        Msg::MsgEspI2cMaster(msg) => match msg {
            MsgEspI2cMaster::MCF8329A(v) => vec![
                canopen_std::MsgIn::ObjectDictWrite {
                    index: 0x2080,
                    subindex: 0,
                    value: canopen_std::types::Value::Unsigned32(v.ISD_CONFIG.into()),
                },
                canopen_std::MsgIn::ObjectDictWrite {
                    index: 0x2082,
                    subindex: 0,
                    value: canopen_std::types::Value::Unsigned32(v.REV_DRIVE_CONFIG.into()),
                },
                canopen_std::MsgIn::ObjectDictWrite {
                    index: 0x20E0,
                    subindex: 0,
                    value: canopen_std::types::Value::Unsigned32(v.GATE_DRIVER_FAULT_STATUS.into()),
                },
                canopen_std::MsgIn::ObjectDictWrite {
                    index: 0x20E2,
                    subindex: 0,
                    value: canopen_std::types::Value::Unsigned32(v.CONTROLLER_FAULT_STATUS.into()),
                },
                canopen_std::MsgIn::ObjectDictWrite {
                    index: 0x20E8,
                    subindex: 0,
                    value: canopen_std::types::Value::Unsigned32(v.ALGO_STATUS_MPET.into()),
                },
                canopen_std::MsgIn::ObjectDictWrite {
                    index: 0x2196,
                    subindex: 0,
                    value: canopen_std::types::Value::Unsigned16(v.ALGORITHM_STATE.into()),
                },
                canopen_std::MsgIn::ObjectDictWrite {
                    index: 0x245C,
                    subindex: 0,
                    value: canopen_std::types::Value::Real32(v.VM_VOLTAGE.voltage),
                },
            ],
            MsgEspI2cMaster::Diag(_) => return Ok(None),
        },
        _ => return Ok(None),
    };

    Ok(Some(msgs_in))
}
