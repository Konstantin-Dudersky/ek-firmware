use canopen_std::{MsgOut, objects};

use crate::msg::*;

pub fn canopen_fn_output(msg_out: &MsgOut) -> anyhow::Result<Option<Vec<Msg>>> {
    let msg = match msg_out {
        MsgOut::FrameToBus { .. } => return Ok(None),
        MsgOut::NmtStateChanged(v) => MsgCan::NmtStateChanged(*v),
        MsgOut::SyncReceived { .. } => return Ok(None),
        MsgOut::ObjectChanged {
            index,
            subindex,
            value,
        } => match (index, subindex) {
            (0x2000, 1) => MsgCan::SetRqState(value.try_into()?),
            (0x2100, 0) => {
                let value = value.get_unsigned32()?;
                if [
                    1_000_000, 800_000, 500_000, 250_000, 125_000, 100_000, 50_000, 20_000, 10_000,
                ]
                .contains(&value)
                {
                    MsgCan::SetCanBitrate(value)
                } else {
                    return Ok(None);
                }
            }
            (0x2101, 0) => {
                let node_address: objects::NodeId = value.try_into()?;
                MsgCan::SetNodeAddress(node_address)
            }

            _ => return Ok(None),
        },
        MsgOut::SdoClientReadResponse { .. } => return Ok(None),
        MsgOut::HeartbeatMonitor { .. } => return Ok(None),
    };
    Ok(Some(
        vec![msg].into_iter().map(Msg::MsgCan).collect::<Vec<_>>(),
    ))
}
