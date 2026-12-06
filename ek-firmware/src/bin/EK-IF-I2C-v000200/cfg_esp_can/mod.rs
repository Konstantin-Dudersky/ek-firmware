mod canopen_objects;

use std::time::Duration;

use esp_idf_svc::hal::{can::CAN, gpio::AnyIOPin};
use rsiot::{
    components::{cmp_esp_can::*, shared_tasks::ConfigCANopenNode},
    components_config::can_general::{CanFrame, CanSettings, CanSettingsBitrate},
};

use crate::Stg;
use crate::msg::*;

pub fn cmp(
    _stg: Stg,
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
        fn_input: move |_: &Msg| Ok(None),
        fn_output: |_| Ok(None),
        period: Duration::from_millis(1_000),
        filters: vec![],
        canopen_node: Some(ConfigCANopenNode {
            fn_input: canopen_fn_input,
            fn_output: |_msg_out| Ok(None),
            node_id: 0x02,
            eds_file: "",
            objects: canopen_objects::canopen_objects(),
        }),
    };

    Cmp::new(config)
}

fn canopen_fn_input(msg: &Msg) -> anyhow::Result<Option<Vec<canopen_std::MsgIn>>> {
    let msgs_in = match msg {
        Msg::MsgEspI2cMaster(msg) => match msg {
            MsgEspI2cMaster::Mlx90614Ch0(v) => vec![
                canopen_std::MsgIn::ObjectDictWrite {
                    index: 0x2000,
                    subindex: 1,
                    value: canopen_std::types::Value::Real32(v.temp_ambient),
                },
                canopen_std::MsgIn::ObjectDictWrite {
                    index: 0x2000,
                    subindex: 2,
                    value: canopen_std::types::Value::Real32(v.temp_object1),
                },
                canopen_std::MsgIn::ObjectDictWrite {
                    index: 0x2000,
                    subindex: 3,
                    value: canopen_std::types::Value::Real32(v.temp_object2),
                },
            ],

            MsgEspI2cMaster::Mlx90614Ch1(v) => vec![
                canopen_std::MsgIn::ObjectDictWrite {
                    index: 0x2001,
                    subindex: 1,
                    value: canopen_std::types::Value::Real32(v.temp_ambient),
                },
                canopen_std::MsgIn::ObjectDictWrite {
                    index: 0x2001,
                    subindex: 2,
                    value: canopen_std::types::Value::Real32(v.temp_object1),
                },
                canopen_std::MsgIn::ObjectDictWrite {
                    index: 0x2001,
                    subindex: 3,
                    value: canopen_std::types::Value::Real32(v.temp_object2),
                },
            ],

            MsgEspI2cMaster::Diag(_) => return Ok(None),
        },
        _ => return Ok(None),
    };

    Ok(Some(msgs_in))
}
