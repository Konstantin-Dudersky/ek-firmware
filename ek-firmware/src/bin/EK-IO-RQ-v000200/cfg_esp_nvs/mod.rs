use ek_firmware::constants::NvsCanSettings;
use rsiot::components::cmp_esp_nvs::*;
use serde::{Deserialize, Serialize};

use crate::msg::*;

pub fn cmp() -> Cmp<Msg, NvsData> {
    let config = Config {
        namespace: "data".into(),
        fn_input: |storage: &NvsData, msg| {
            let msg = msg.get_custom_data()?;

            let storage = match msg {
                Msg::MsgCan(msg) => match msg {
                    MsgCan::SetRqState(..) => return None,
                    MsgCan::NmtStateChanged(..) => return None,
                    MsgCan::SetCanBitrate(v) => NvsData {
                        can: NvsCanSettings {
                            can_bitrate: v,
                            ..storage.can
                        },
                    },
                    MsgCan::SetNodeAddress(v) => NvsData {
                        can: NvsCanSettings {
                            node_id: v,
                            ..storage.can
                        },
                    },
                },

                _ => return None,
            };

            Some(storage)
        },
        fn_output: |_| vec![],
    };

    Cmp::new(config)
}

#[allow(non_snake_case)]
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct NvsData {
    pub can: NvsCanSettings,
}
