//! Прошивка для модуля EK-DR-StepA-v0.2.0

mod cfg_derive;
mod cfg_esp_can;
mod cfg_esp_i2c_master;
mod cfg_esp_nvs;
mod cfg_gpio;
mod cfg_inject_single;
mod msg;

use std::time::Duration;

use esp_idf_svc::{
    hal::{peripherals::Peripherals, reset::ResetReason},
    sys::link_patches,
};
use rsiot::{
    components::cmp_esp_nvs::load_data_from_nvs,
    executor::{ComponentExecutor, ComponentExecutorConfig},
    logging::LogConfig,
};
use tokio::task::LocalSet;
use tracing::{info, level_filters::LevelFilter};

use msg::*;

#[tokio::main(flavor = "current_thread")]
async fn main() -> anyhow::Result<()> {
    link_patches();

    LogConfig {
        esp_filter_level: LevelFilter::TRACE,
    }
    .run()?;

    info!("Reset reason: {:?}", ResetReason::get());

    let nvs_data: cfg_esp_nvs::NvsData = load_data_from_nvs("data")?;

    info!("Load config from NVS: {:?}", nvs_data);

    // ESP -----------------------------------------------------------------------------------------
    let peripherals = Peripherals::take()?;

    let i2c = peripherals.i2c0;
    let pin_i2c_scl = peripherals.pins.gpio0.into();
    let pin_i2c_sda = peripherals.pins.gpio1.into();

    let pin_rst = peripherals.pins.gpio2.into();

    let can = peripherals.can;
    let pin_can_tx = peripherals.pins.gpio7.into();
    let pin_can_rx = peripherals.pins.gpio10.into();

    let executor_config = ComponentExecutorConfig::<Msg> {
        buffer_size: 100,
        fn_auth: |msg, _| Some(msg),
        delay_publish: Duration::from_millis(100),
        fn_tokio_metrics: |_| None,
    };

    let local_set = LocalSet::new();

    local_set.spawn_local(async move {
        ComponentExecutor::<Msg>::new(executor_config)
            .add_cmp(cfg_esp_i2c_master::cmp(i2c, pin_i2c_sda, pin_i2c_scl))
            .add_cmp(cfg_derive::cmp())
            .add_cmp(cfg_esp_can::cmp(
                nvs_data.clone(),
                can,
                pin_can_tx,
                pin_can_rx,
            ))
            .add_cmp(cfg_inject_single::cmp(nvs_data.clone()))
            .add_cmp(cfg_gpio::cmp(pin_rst))
            .add_cmp(cfg_esp_nvs::cmp())
            .wait_result()
            .await?;

        Ok(()) as anyhow::Result<()>
    });
    local_set.await;

    Ok(())
}
