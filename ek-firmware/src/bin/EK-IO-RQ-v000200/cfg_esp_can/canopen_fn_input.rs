use canopen_std::{MsgIn, objects, types::Value};

use crate::msg::*;

pub fn canopen_fn_input(msg: &Msg) -> anyhow::Result<Option<Vec<canopen_std::MsgIn>>> {
    let msgs_in = match msg {
        Msg::MsgDerive(msg) => match msg {
            MsgDerive::SetRqState(v) => vec![MsgIn::ObjectDictWrite {
                index: 0x2000,
                subindex: 1,
                value: v.into(),
            }],
        },

        Msg::MsgInjectSingle(MsgInjectSingle::NvsData(v)) => {
            vec![
                MsgIn::ObjectDictWrite {
                    index: 0x2100,
                    subindex: 0,
                    value: Value::Unsigned32(v.can.can_bitrate),
                },
                MsgIn::ObjectDictWrite {
                    index: objects::NodeId::INDEX,
                    subindex: 0,
                    value: v.can.node_id.into(),
                },
            ]
        }

        _ => return Ok(None),
    };

    Ok(Some(msgs_in))
}
