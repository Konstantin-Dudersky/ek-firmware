use std::time::Duration;

use rsiot::components::cmp_inject_periodic::*;

use crate::msg::*;

pub fn cmp() -> Cmp<Msg, impl FnMut() -> Vec<Msg>> {
    let mut counter: u128 = 0;
    let config = Config {
        period: Duration::from_millis(1000),
        fn_periodic: move || {
            let msg = Msg::MsgInjectPeriodic(MsgInjectPeriodic::PinState(counter));
            counter += 1;
            vec![msg]
        },
    };

    Cmp::new(config)
}
