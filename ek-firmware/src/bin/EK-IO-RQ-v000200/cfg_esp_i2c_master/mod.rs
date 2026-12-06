mod fn_input;
mod fn_output;

use std::time::Duration;

use esp_idf_svc::hal::{gpio::AnyIOPin, i2c::I2c};
use rsiot::{
    components::cmp_esp_i2c_master::*, components_config::i2c_master::I2cAddress,
    executor::Component,
};
use rsiot_devices::i2c::MCP23017::{self, ConfigPin};

use super::msg::*;
use fn_input::fn_input;
use fn_output::fn_output;

pub fn cmp<TI2c>(
    i2c: TI2c,
    pin_i2c_sda: AnyIOPin<'static>,
    pin_i2c_scl: AnyIOPin<'static>,
) -> Component<Config<Msg, TI2c>, Msg>
where
    TI2c: I2c + 'static,
{
    let mcp23017 = MCP23017::Device {
        request_period: Duration::from_millis(100),
        address: I2cAddress::Direct { address: 0x20 },
        pin_gpa0: ConfigPin::Output,
        pin_gpa1: ConfigPin::Output,
        pin_gpa2: ConfigPin::Output,
        pin_gpa3: ConfigPin::Output,
        pin_gpa4: ConfigPin::Output,
        pin_gpa5: ConfigPin::Output,
        pin_gpa6: ConfigPin::Output,
        pin_gpa7: ConfigPin::Output,
        pin_gpb0: ConfigPin::Output,
        pin_gpb1: ConfigPin::Output,
        pin_gpb2: ConfigPin::Output,
        pin_gpb3: ConfigPin::Output,
        pin_gpb4: ConfigPin::Output,
        pin_gpb5: ConfigPin::Output,
        pin_gpb6: ConfigPin::Output,
        pin_gpb7: ConfigPin::Output,
        fn_input,
        fn_output,
    };

    let config = Config {
        i2c,
        sda: pin_i2c_sda,
        scl: pin_i2c_scl,
        baudrate: ConfigBaudrate::Standard,
        pullup_enable: true,
        devices: vec![Box::new(mcp23017)],
        fn_diag: |diag| Msg::MsgI2cMaster(MsgI2cMaster::Diag(diag.clone())),
        fn_diag_period: Duration::from_millis(1_000),
        timeout: Duration::from_millis(50),
    };

    Cmp::new(config)
}
