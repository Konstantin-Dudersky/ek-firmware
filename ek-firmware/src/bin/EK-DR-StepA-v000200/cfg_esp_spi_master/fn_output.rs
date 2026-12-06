use rsiot_devices::spi::TMC5160A::Buffer;

use crate::msg::*;

pub fn fn_output(buffer: &mut Buffer) -> Vec<Msg> {
    let mut msgs = vec![];

    if let Some(v) = buffer.read_data.GSTAT.take() {
        let msg = MsgEspSpiMaster::GSTAT(v);
        msgs.push(msg);
    }
    if let Some(v) = buffer.read_data.IOIN.take() {
        let msg = MsgEspSpiMaster::IOIN(v);
        msgs.push(msg);
    }
    if let Some(v) = buffer.read_data.OFFSET_READ.take() {
        let msg = MsgEspSpiMaster::OFFSET_READ(v);
        msgs.push(msg);
    }
    if let Some(v) = buffer.read_data.TSTEP.take() {
        let msg = MsgEspSpiMaster::TSTEP(v);
        msgs.push(msg);
    }
    if let Some(v) = buffer.read_data.XACTUAL.take() {
        let msg = MsgEspSpiMaster::XACTUAL(v);
        msgs.push(msg);
    }
    if let Some(v) = buffer.read_data.VACTUAL.take() {
        let msg = MsgEspSpiMaster::VACTUAL(v);
        msgs.push(msg);
    }
    if let Some(v) = buffer.read_data.RAMP_STAT.take() {
        let msg = MsgEspSpiMaster::RAMP_STAT(v);
        msgs.push(msg);
    }
    if let Some(v) = buffer.read_data.XLATCH.take() {
        let msg = MsgEspSpiMaster::XLATCH(v);
        msgs.push(msg);
    }
    if let Some(v) = buffer.read_data.DRV_STATUS.take() {
        let msg = MsgEspSpiMaster::DRV_STATUS(v);
        msgs.push(msg);
    }
    if let Some(v) = buffer.read_data.PWM_SCALE.take() {
        let msg = MsgEspSpiMaster::PWM_SCALE(v);
        msgs.push(msg);
    }
    if let Some(v) = buffer.read_data.PWM_AUTO.take() {
        let msg = MsgEspSpiMaster::PWM_AUTO(v);
        msgs.push(msg);
    }
    if let Some(v) = buffer.read_data.LOST_STEPS.take() {
        let msg = MsgEspSpiMaster::LOST_STEPS(v);
        msgs.push(msg);
    }

    msgs.into_iter().map(Msg::MsgEspSpiMaster).collect()
}
