use rsiot::components::cmp_inject_single::*;

use crate::msg::*;

pub fn cmp(nvs_data: crate::cfg_esp_nvs::NvsData) -> Cmp<Msg, impl FnOnce() -> Vec<Msg>> {
    let config = Config {
        fn_output: move || vec![Msg::MsgInjectSingle(MsgInjectSingle::NvsData(nvs_data))],
    };

    Cmp::new(config)
}
