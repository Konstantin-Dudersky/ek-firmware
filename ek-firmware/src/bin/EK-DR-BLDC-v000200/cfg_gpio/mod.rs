use esp_idf_svc::hal::gpio::AnyOutputPin;
use rsiot::components::cmp_esp_gpio::*;

use crate::msg::*;

pub fn cmp(
    pin_drvoff: AnyOutputPin<'static>,
    pin_wake: AnyOutputPin<'static>,
    pin_brake: AnyOutputPin<'static>,
) -> Cmp<Msg> {
    let cfg = Config {
        inputs: vec![],
        outputs: vec![
            ConfigGpioOutput {
                peripherals: pin_drvoff,
                fn_input: |_msg| None,
                default: false,
            },
            ConfigGpioOutput {
                peripherals: pin_wake,
                fn_input: |msg| match msg {
                    Msg::MsgPlc(MsgPlc::PlcOutput(q)) => Some(q.start_motor),
                    _ => None,
                },
                default: true,
            },
            ConfigGpioOutput {
                peripherals: pin_brake,
                fn_input: |msg| match msg {
                    _ => None,
                },
                default: false,
            },
        ],
    };
    Cmp::new(cfg)
}
