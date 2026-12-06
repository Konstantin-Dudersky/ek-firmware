//! Общие настройки для всех модулей

use canopen_std::{NodeId, objects};
use rsiot::components_config::can_general::CanSettingsBitrate;
use serde::{Deserialize, Serialize};

/// Скорость CAN-шины
pub const CAN_BITRATE: CanSettingsBitrate = CanSettingsBitrate::Standard {
    bitrate: 500_000,
    sample_point: None,
};

/// Настройки CAN-шины, хранящиеся в NVS
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct NvsCanSettings {
    /// Адрес узла
    pub node_id: objects::NodeId,

    /// Скорость CAN-шины
    pub can_bitrate: u32,
}
impl Default for NvsCanSettings {
    fn default() -> Self {
        Self {
            node_id: objects::NodeId {
                node_id: NodeId::new(2).unwrap(),
            },
            can_bitrate: 500_000,
        }
    }
}
