use std::time::Duration;

use esp_idf_svc::hal::{gpio::AnyIOPin, i2c::I2c};
use rsiot::{components::cmp_esp_i2c_master::*, components_config::i2c_master::I2cAddress};
use rsiot_devices::i2c::MLX90614;

use crate::msg::*;

pub fn cmp<TI2c>(
    i2c: TI2c,
    pin_sda: AnyIOPin<'static>,
    pin_scl: AnyIOPin<'static>,
) -> Cmp<Msg, TI2c>
where
    TI2c: I2c + 'static,
{
    let mlx90614_ch0 = MLX90614::Device {
        address: I2cAddress::Mux {
            mux_address: 0x70,
            channel: 6,
            address: 0x5A,
        },
        request_period: Duration::from_millis(500),
        fn_input: |_, _| (),
        fn_output: |buffer| {
            tracing::info!("CH0: {:?}", buffer.output_data());
            let msg = Msg::MsgEspI2cMaster(MsgEspI2cMaster::Mlx90614Ch0(buffer.output_data()));
            vec![msg]
        },
    };

    let mlx90614_ch1 = MLX90614::Device {
        address: I2cAddress::Mux {
            mux_address: 0x70,
            channel: 4,
            address: 0x5A,
        },
        request_period: Duration::from_millis(500),
        fn_input: |_, _| (),
        fn_output: |buffer| {
            tracing::info!("CH1: {:?}", buffer.output_data());
            let msg = Msg::MsgEspI2cMaster(MsgEspI2cMaster::Mlx90614Ch1(buffer.output_data()));
            vec![msg]
        },
    };

    let config = Config {
        i2c,
        sda: pin_sda,
        scl: pin_scl,
        baudrate: ConfigBaudrate::Standard,
        pullup_enable: false,
        timeout: Duration::from_millis(50),
        devices: vec![Box::new(mlx90614_ch0), Box::new(mlx90614_ch1)],
        fn_diag: |diag| Msg::MsgEspI2cMaster(MsgEspI2cMaster::Diag(diag.clone())),
        fn_diag_period: Duration::from_millis(1000),
    };

    Cmp::new(config)
}
