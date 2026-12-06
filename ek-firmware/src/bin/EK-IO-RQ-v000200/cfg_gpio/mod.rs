use esp_idf_svc::hal::gpio::AnyOutputPin;
use rsiot::components::cmp_esp_gpio::*;

use crate::msg::*;

pub fn cmp(pin_drv_en: AnyOutputPin<'static>) -> Cmp<Msg> {
    let cfg = Config {
        inputs: vec![],
        outputs: vec![ConfigGpioOutput {
            peripherals: pin_drv_en,
            fn_input: |_| None,
            default: true,
        }],
    };
    Cmp::new(cfg)
}
