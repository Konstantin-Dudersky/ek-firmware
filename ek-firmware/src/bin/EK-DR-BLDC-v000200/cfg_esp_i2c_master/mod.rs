use std::time::Duration;

use esp_idf_svc::hal::{gpio::AnyIOPin, i2c::I2c};
use rsiot::{components::cmp_esp_i2c_master::*, components_config::i2c_master::I2cAddress};
use rsiot_devices::i2c::MCF8329A;

use crate::msg::*;

pub fn cmp<TI2c>(
    i2c: TI2c,
    pin_sda: AnyIOPin<'static>,
    pin_scl: AnyIOPin<'static>,
) -> Cmp<Msg, TI2c>
where
    TI2c: I2c + 'static,
{
    let mcf8329a = MCF8329A::Device {
        address: I2cAddress::Direct { address: 0x01 },
        request_period: Duration::from_millis(1000),
        fn_input: |msg, buffer| (),
        fn_output: |buffer| {
            vec![Msg::MsgEspI2cMaster(MsgEspI2cMaster::MCF8329A(
                buffer.output_data(),
            ))]
        },
    };

    let config = Config {
        i2c,
        sda: pin_sda,
        scl: pin_scl,
        baudrate: ConfigBaudrate::Standard,
        pullup_enable: false,
        timeout: Duration::from_millis(100),
        devices: vec![Box::new(mcf8329a)],
        fn_diag: |diag| Msg::MsgEspI2cMaster(MsgEspI2cMaster::Diag(diag.clone())),
        fn_diag_period: Duration::from_millis(1000),
    };

    Cmp::new(config)
}
