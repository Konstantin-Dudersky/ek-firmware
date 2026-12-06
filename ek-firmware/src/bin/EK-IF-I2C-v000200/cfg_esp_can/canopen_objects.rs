use std::time::Duration;

use canopen_std::{
    objects,
    types::{EntryRecord, Object},
};

pub fn canopen_objects() -> Vec<Object> {
    vec![
        objects::ManufacturerDeviceName {
            name: "EK-IF-I2C-v0.2.0".to_string(),
        }
        .into(),
        canopen_std::objects::ProducerHeartbeatTime {
            heartbeat_time: Duration::from_millis(5000),
        }
        .into(),
        canopen_std::objects::SdoServer {
            seq_number: 0,
            sdo_exist: true,
            cob_id_client_to_server: canopen_std::objects::SdoServerCobId::RelativeSelfNodeId(
                0x600,
            ),
            cob_id_server_to_client: canopen_std::objects::SdoServerCobId::RelativeSelfNodeId(
                0x580,
            ),
            node_id_sdo_server: canopen_std::types::NodeId::new(1).unwrap(),
        }
        .into(),
        canopen_std::objects::TpdoCommunication {
            seq_number: 0,
            pdo_exist: true,
            cob_id: canopen_std::objects::PdoCommunicationCobId::RelativeSelfNodeId,
            transmission_type: canopen_std::objects::TpdoTransmissionType::EventDrivenManufacturer,
            inhibit_time: Duration::from_millis(100),
            event_timer: Duration::from_millis(1000),
            sync_start_value: 0,
        }
        .into(),
        canopen_std::objects::TpdoMapping {
            seq_number: 0,
            items: vec![
                canopen_std::objects::PdoMappingItem {
                    index: 0x2000,
                    subindex: 1,
                    length: 32,
                },
                canopen_std::objects::PdoMappingItem {
                    index: 0x2000,
                    subindex: 2,
                    length: 32,
                },
            ],
        }
        .into(),
        canopen_std::objects::TpdoCommunication {
            seq_number: 1,
            pdo_exist: true,
            cob_id: canopen_std::objects::PdoCommunicationCobId::RelativeSelfNodeId,
            transmission_type: canopen_std::objects::TpdoTransmissionType::EventDrivenManufacturer,
            inhibit_time: Duration::from_millis(100),
            event_timer: Duration::from_millis(1000),
            sync_start_value: 0,
        }
        .into(),
        canopen_std::objects::TpdoMapping {
            seq_number: 1,
            items: vec![
                canopen_std::objects::PdoMappingItem {
                    index: 0x2001,
                    subindex: 1,
                    length: 32,
                },
                canopen_std::objects::PdoMappingItem {
                    index: 0x2001,
                    subindex: 2,
                    length: 32,
                },
            ],
        }
        .into(),
        canopen_std::types::ObjectRecord {
            index: 0x2000,
            name: "Channel0".into(),
            entries: vec![
                EntryRecord {
                    subindex: 1,
                    description: "Ambient temperature".to_string(),
                    access_type: canopen_std::types::AccessType::Ro,
                    pdo_mapping: false,
                    value: canopen_std::types::Value::Real32(0.0),
                },
                EntryRecord {
                    subindex: 2,
                    description: "Object temperature 1".to_string(),
                    access_type: canopen_std::types::AccessType::Ro,
                    pdo_mapping: false,
                    value: canopen_std::types::Value::Real32(0.0),
                },
                EntryRecord {
                    subindex: 3,
                    description: "Object temperature 2".to_string(),
                    access_type: canopen_std::types::AccessType::Ro,
                    pdo_mapping: false,
                    value: canopen_std::types::Value::Real32(0.0),
                },
            ],
        }
        .into(),
        canopen_std::types::ObjectRecord {
            index: 0x2001,
            name: "Channel1".into(),
            entries: vec![
                EntryRecord {
                    subindex: 1,
                    description: "Ambient temperature".to_string(),
                    access_type: canopen_std::types::AccessType::Ro,
                    pdo_mapping: false,
                    value: canopen_std::types::Value::Real32(0.0),
                },
                EntryRecord {
                    subindex: 2,
                    description: "Object temperature 1".to_string(),
                    access_type: canopen_std::types::AccessType::Ro,
                    pdo_mapping: false,
                    value: canopen_std::types::Value::Real32(0.0),
                },
                EntryRecord {
                    subindex: 3,
                    description: "Object temperature 2".to_string(),
                    access_type: canopen_std::types::AccessType::Ro,
                    pdo_mapping: false,
                    value: canopen_std::types::Value::Real32(0.0),
                },
            ],
        }
        .into(),
    ]
}
