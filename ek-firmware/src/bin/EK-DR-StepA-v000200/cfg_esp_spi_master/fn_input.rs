use crate::msg::{MsgCan, *};

use rsiot_devices::spi::TMC5160A::Buffer;

pub fn fn_input(msg: &Msg, buffer: &mut Buffer) {
    if let Msg::MsgCan(msg) = msg {
        match msg {
            MsgCan::GCONF(v) => buffer.write_data.GCONF = Some(*v),
            MsgCan::GSTAT(v) => buffer.write_data.GSTAT = Some(*v),
            MsgCan::DRV_CONF(v) => buffer.write_data.DRV_CONF = Some(*v),
            MsgCan::GLOBALSCALER(v) => buffer.write_data.GLOBALSCALER = Some(*v),
            MsgCan::IHOLD_IRUN(v) => buffer.write_data.IHOLD_IRUN = Some(*v),
            MsgCan::TPWMTHRS(v) => buffer.write_data.TPWMTHRS = Some(*v),
            MsgCan::THIGH(v) => buffer.write_data.THIGH = Some(*v),
            MsgCan::RAMPMODE(v) => buffer.write_data.RAMPMODE = Some(*v),
            MsgCan::XACTUAL(v) => buffer.write_data.XACTUAL = Some(*v),
            MsgCan::VSTART(v) => buffer.write_data.VSTART = Some(*v),
            MsgCan::A1(v) => buffer.write_data.A1 = Some(*v),
            MsgCan::V1(v) => buffer.write_data.V1 = Some(*v),
            MsgCan::AMAX(v) => buffer.write_data.AMAX = Some(*v),
            MsgCan::VMAX(v) => buffer.write_data.VMAX = Some(*v),
            MsgCan::DMAX(v) => buffer.write_data.DMAX = Some(*v),
            MsgCan::D1(v) => buffer.write_data.D1 = Some(*v),
            MsgCan::VSTOP(v) => buffer.write_data.VSTOP = Some(*v),
            MsgCan::TZEROWAIT(v) => buffer.write_data.TZEROWAIT = Some(*v),
            MsgCan::XTARGET(v) => buffer.write_data.XTARGET = Some(*v),
            MsgCan::VDCMIN(v) => buffer.write_data.VDCMIN = Some(*v),
            MsgCan::SW_MODE(v) => buffer.write_data.SW_MODE = Some(*v),
            MsgCan::RAMP_STAT(v) => buffer.write_data.RAMP_STAT = Some(*v),
            MsgCan::CHOPCONF(v) => buffer.write_data.CHOPCONF = Some(*v),
            MsgCan::PWMCONF(v) => buffer.write_data.PWMCONF = Some(*v),
        }
    }
}
