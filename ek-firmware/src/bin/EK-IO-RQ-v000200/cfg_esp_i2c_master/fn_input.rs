use crate::msg::*;

use rsiot_devices::i2c::MCP23017::{Buffer, WriteOutput};

pub fn fn_input(msg: &Msg, buffer: &mut Buffer) {
    if let Msg::MsgDerive(msg) = msg {
        match msg {
            MsgDerive::SetRqState(v) => {
                buffer.write_data.set_outputs_a = Some(WriteOutput {
                    gp0: v.CH7,
                    gp1: v.CH6,
                    gp2: v.CH5,
                    gp3: v.CH4,
                    gp4: v.CH3,
                    gp5: v.CH2,
                    gp6: v.CH1,
                    gp7: v.CH0,
                })
            }
        }
    }
}
