use canopen_std::NmtState;
use ek_firmware_common::EK_IO_RQ_v000200::Obj2000_1;
use rsiot::components::cmp_derive::*;

use crate::msg::*;

pub fn cmp() -> Cmp<Msg, Buffer> {
    let config = Config {
        output_send: ConfigOutputSend::OnEveryChange,
        fn_input: |msg, buffer: &Buffer| {
            let buffer = match msg {
                Msg::MsgCan(msg) => match msg {
                    MsgCan::SetRqState(v) => {
                        let obj2000_1 = match buffer.nmt_state {
                            NmtState::Operational => *v,
                            _ => Default::default(),
                        };
                        Buffer {
                            obj2000_1,
                            ..*buffer
                        }
                    }
                    MsgCan::NmtStateChanged(v) => {
                        let obj2000_1 = match v {
                            NmtState::Operational => buffer.obj2000_1,
                            _ => Default::default(),
                        };

                        Buffer {
                            nmt_state: *v,
                            obj2000_1,
                        }
                    }
                    _ => return None,
                },
                _ => return None,
            };
            Some(buffer)
        },
        fn_output: |buffer| {
            let rq_state = match buffer.nmt_state {
                NmtState::Operational => buffer.obj2000_1,
                _ => Default::default(),
            };
            Msg::MsgDerive(MsgDerive::SetRqState(rq_state))
        },
    };

    Cmp::new(config)
}

#[derive(Clone, Default)]
pub struct Buffer {
    pub nmt_state: NmtState,
    pub obj2000_1: Obj2000_1,
}

impl BufferBound for Buffer {}
