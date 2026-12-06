use std::time::Duration;

use ek_firmware::can_msg;
use embedded_can::Frame;
use esp_idf_svc::hal::{can::CAN, gpio::AnyIOPin};
use rsiot::{
    components::cmp_esp_can::*,
    components_config::can_general::{CanFilter, CanFrame, CanSettings, CanSettingsBitrate},
};
use tracing::info;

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
                Msg::MsgEspSpiMaster(msg) => match msg {
                    MsgEspSpiMaster::Ch0(v) => {
                        let msg_ch0 =
                            can_msg::EkIoAiwChannelStatus::new(stg.module_address, 0, *v as f32)?;

                        let frame_ch0 = CanFrame::Normal {
                            id: msg_ch0.id().into(),
                            data: msg_ch0.data().into(),
                        };

                        vec![frame_ch0]
                    }
                    MsgEspSpiMaster::Ch1(v) => {
                        info!("Ch1: {}", v);
                        let msg_ch1 =
                            can_msg::EkIoAiwChannelStatus::new(stg.module_address, 1, *v as f32)?;

                        let frame_ch1 = CanFrame::Normal {
                            id: msg_ch1.id().into(),
                            data: msg_ch1.data().into(),
                        };

                        vec![frame_ch1]
                    }
                    MsgEspSpiMaster::Ch2(v) => {
                        let msg_ch2 =
                            can_msg::EkIoAiwChannelStatus::new(stg.module_address, 2, *v as f32)?;

                        let frame_ch2 = CanFrame::Normal {
                            id: msg_ch2.id().into(),
                            data: msg_ch2.data().into(),
                        };

                        vec![frame_ch2]
                    }
                    MsgEspSpiMaster::Ch3(v) => {
                        let msg_ch3 =
                            can_msg::EkIoAiwChannelStatus::new(stg.module_address, 3, *v as f32)?;

                        let frame_ch3 = CanFrame::Normal {
                            id: msg_ch3.id().into(),
                            data: msg_ch3.data().into(),
                        };

                        vec![frame_ch3]
                    }
                    _ => vec![],
                },

                Msg::MsgDerive(msg) => match msg {
                    MsgDerive::ModuleStatus { temperature } => {
                        let msg = can_msg::EkIoAiwModuleStatus::new(
                            stg.module_address,
                            *temperature as f32 - 273.15,
                        )?;
                        let frame_status = CanFrame::Normal {
                            id: msg.id().into(),
                            data: msg.data().into(),
                        };
                        vec![frame_status]
                    }
                },

                Msg::MsgInjectSingle(msg) => match msg {
                    MsgInjectSingle::Started(()) => {
                        let msg = can_msg::EkModuleStarted::new(
                            0,
                            can_msg::EkModuleStartedModuleType::EkioAiw,
                        )?;
                        let frame_started = CanFrame::Normal {
                            id: msg.id().into(),
                            data: msg.data().into(),
                        };
                        vec![frame_started]
                    }
                },

                _ => return Ok(None),
            };
            Ok(Some(frames))
        },
        fn_output: |_frame| Ok(Some(vec![])),
        period: Duration::from_millis(1_000),
        filters: vec![CanFilter::Extended {
            id: 0x00_00_01_00,
            mask: 0x00_00_FF_00,
        }],
        canopen_node: None,
    };

    Cmp::new(config)
}
