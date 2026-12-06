mod fn_input;
mod fn_output;

use std::time::Duration;

use esp_idf_svc::hal::{gpio::AnyIOPin, spi::Spi};
use rsiot::{components::cmp_esp_spi_master::*, executor::Component};
use rsiot_devices::spi::TMC5160A;

use super::msg::*;
use fn_input::fn_input;
use fn_output::fn_output;

pub fn cmp<TSpi>(
    spi: TSpi,
    pin_miso: AnyIOPin<'static>,
    pin_mosi: AnyIOPin<'static>,
    pin_sck: AnyIOPin<'static>,
    pin_cs: AnyIOPin<'static>,
    nvs: crate::cfg_esp_nvs::NvsData,
) -> Component<Config<Msg, TSpi>, Msg>
where
    TSpi: Spi + 'static,
{
    let tmc5160_comm = ConfigDevicesCommSettings {
        pin_cs,
        baudrate: 1_000_000,
        spi_mode: ConfigDeviceSpiMode::Mode3,
    };

    let tmc5160 = TMC5160A::Device {
        request_period: Duration::from_millis(100),
        default_data: TMC5160A::DefaultData {
            GCONG: nvs.GCONF,
            GLOBALSCALER: nvs.GLOBALSCALER,
            DRV_CONF: nvs.DRV_CONF,
            IHOLD_IRUN: nvs.IHOLD_IRUN,
            TPWMTHRS: nvs.TPWMTHRS,
            THIGH: nvs.THIGH,
            VSTART: nvs.VSTART,
            A1: nvs.A1,
            V1: nvs.V1,
            AMAX: nvs.AMAX,
            VMAX: nvs.VMAX,
            DMAX: nvs.DMAX,
            D1: nvs.D1,
            VSTOP: nvs.VSTOP,
            TZEROWAIT: nvs.TZEROWAIT,
            VDCMIN: nvs.VDCMIN,
            SW_MODE: nvs.SW_MODE,
            CHOPCONF: nvs.CHOPCONF,
            PWMCONF: nvs.PWMCONF,
        },
        fn_input,
        fn_output,
    };

    let config = Config {
        spi,
        pin_miso,
        pin_mosi,
        pin_sck,
        devices_comm_settings: vec![tmc5160_comm],
        devices: vec![Box::new(tmc5160)],
        fn_diag: |diag| Msg::MsgEspSpiMaster(MsgEspSpiMaster::Diag(diag.clone())),
        fn_diag_period: Duration::from_millis(1_000),
    };

    Cmp::new(config)
}
