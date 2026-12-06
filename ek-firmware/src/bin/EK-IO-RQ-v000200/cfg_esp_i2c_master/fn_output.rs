use rsiot_devices::i2c::MCP23017::Buffer;

use crate::msg::*;

pub fn fn_output(_buffer: &mut Buffer) -> Vec<Msg> {
    vec![]
}
