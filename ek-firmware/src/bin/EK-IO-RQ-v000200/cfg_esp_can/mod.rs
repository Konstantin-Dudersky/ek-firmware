mod canopen_fn_input;
mod canopen_fn_output;

use std::time::Duration;

use esp_idf_svc::hal::{can::CAN, gpio::AnyIOPin};
use rsiot::{
    components::{cmp_esp_can::*, shared_tasks::ConfigCANopenNode},
    components_config::can_general::{CanFrame, CanSettings, CanSettingsBitrate},
};

use crate::msg::*;

pub fn cmp(
    nvs_data: crate::cfg_esp_nvs::NvsData,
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
                bitrate: nvs_data.can.can_bitrate,
                sample_point: None,
            },
            ..CanSettings::default()
        },
        fn_input: move |_msg: &Msg| Ok(Some(vec![])),
        fn_output: |_frame| Ok(Some(vec![])),
        period: Duration::from_millis(1_000),
        filters: vec![],
        canopen_node: Some(ConfigCANopenNode {
            fn_input: canopen_fn_input::canopen_fn_input,
            fn_output: canopen_fn_output::canopen_fn_output,
            node_id: nvs_data.can.node_id.node_id.raw(),
            eds_file: include_str!("/mnt/data/projects/ek_modules_eds_dbc/EDS/EK-IO-RQ-v0.2.0.eds"),
            objects: vec![],
        }),
    };

    Cmp::new(config)
}
