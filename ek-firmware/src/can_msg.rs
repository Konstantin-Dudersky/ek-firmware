/// The name of the DBC file this code was generated from
#[allow(dead_code)]
pub const DBC_FILE_NAME: &str = "../ek_modules.dbc";
/// The version of the DBC file this code was generated from
#[allow(dead_code)]
pub const DBC_FILE_VERSION: &str = "";
#[allow(unused_imports)]
use core::ops::BitOr;
#[allow(unused_imports)]
use bitvec::prelude::*;
#[allow(unused_imports)]
use embedded_can::{Id, StandardId, ExtendedId};
/// All messages
#[allow(
    clippy::absurd_extreme_comparisons,
    clippy::excessive_precision,
    clippy::manual_range_contains,
    clippy::unnecessary_cast,
    clippy::useless_conversion,
    unused_comparisons,
    unused_variables,
)]
#[allow(dead_code)]
#[derive(Clone)]
#[derive(Debug)]
pub enum Messages {
    /// EK_watchdog
    EkWatchdog(EkWatchdog),
    /// EK_module_started
    EkModuleStarted(EkModuleStarted),
    /// EK_IO_AIT_module_status
    EkIoAitModuleStatus(EkIoAitModuleStatus),
    /// EK_IO_AIT_channel_status
    EkIoAitChannelStatus(EkIoAitChannelStatus),
    /// EK_IO_AIW_module_status
    EkIoAiwModuleStatus(EkIoAiwModuleStatus),
    /// EK_IO_AIW_channel_status
    EkIoAiwChannelStatus(EkIoAiwChannelStatus),
    /// EK_IO_AIV_status
    EkIoAivStatus(EkIoAivStatus),
    /// EK_IO_DI_status
    EkIoDiStatus(EkIoDiStatus),
    /// EK_IO_RQ_control
    EkIoRqControl(EkIoRqControl),
    /// EK_IO_AIR_channel_status
    EkIoAirChannelStatus(EkIoAirChannelStatus),
    /// EK_IO_AIPDC_module_status
    EkIoAipdcModuleStatus(EkIoAipdcModuleStatus),
    /// EK_IO_AIPDC_channel_status_1
    EkIoAipdcChannelStatus1(EkIoAipdcChannelStatus1),
    /// EK_IO_AIPDC_channel_status_2
    EkIoAipdcChannelStatus2(EkIoAipdcChannelStatus2),
}
#[allow(
    clippy::absurd_extreme_comparisons,
    clippy::excessive_precision,
    clippy::manual_range_contains,
    clippy::unnecessary_cast,
    clippy::useless_conversion,
    unused_comparisons,
    unused_variables,
)]
#[allow(dead_code)]
impl Messages {
    /// Read message from CAN frame
    #[inline(never)]
    pub fn from_can_message(id: Id, payload: &[u8]) -> Result<Self, CanError> {
        let res = match id {
            EkWatchdog::MESSAGE_ID => {
                Messages::EkWatchdog(EkWatchdog::try_from(payload)?)
            }
            EkModuleStarted::MESSAGE_ID => {
                Messages::EkModuleStarted(EkModuleStarted::try_from(payload)?)
            }
            EkIoAitModuleStatus::MESSAGE_ID => {
                Messages::EkIoAitModuleStatus(EkIoAitModuleStatus::try_from(payload)?)
            }
            EkIoAitChannelStatus::MESSAGE_ID => {
                Messages::EkIoAitChannelStatus(EkIoAitChannelStatus::try_from(payload)?)
            }
            EkIoAiwModuleStatus::MESSAGE_ID => {
                Messages::EkIoAiwModuleStatus(EkIoAiwModuleStatus::try_from(payload)?)
            }
            EkIoAiwChannelStatus::MESSAGE_ID => {
                Messages::EkIoAiwChannelStatus(EkIoAiwChannelStatus::try_from(payload)?)
            }
            EkIoAivStatus::MESSAGE_ID => {
                Messages::EkIoAivStatus(EkIoAivStatus::try_from(payload)?)
            }
            EkIoDiStatus::MESSAGE_ID => {
                Messages::EkIoDiStatus(EkIoDiStatus::try_from(payload)?)
            }
            EkIoRqControl::MESSAGE_ID => {
                Messages::EkIoRqControl(EkIoRqControl::try_from(payload)?)
            }
            EkIoAirChannelStatus::MESSAGE_ID => {
                Messages::EkIoAirChannelStatus(EkIoAirChannelStatus::try_from(payload)?)
            }
            EkIoAipdcModuleStatus::MESSAGE_ID => {
                Messages::EkIoAipdcModuleStatus(
                    EkIoAipdcModuleStatus::try_from(payload)?,
                )
            }
            EkIoAipdcChannelStatus1::MESSAGE_ID => {
                Messages::EkIoAipdcChannelStatus1(
                    EkIoAipdcChannelStatus1::try_from(payload)?,
                )
            }
            EkIoAipdcChannelStatus2::MESSAGE_ID => {
                Messages::EkIoAipdcChannelStatus2(
                    EkIoAipdcChannelStatus2::try_from(payload)?,
                )
            }
            id => return Err(CanError::UnknownMessageId(id)),
        };
        Ok(res)
    }
}
/// EK_watchdog
///
/// - Standard ID: 0 (0x0)
/// - Size: 0 bytes
///
/// Периодически рассылается контроллером
#[derive(Clone, Copy)]
pub struct EkWatchdog {
    raw: [u8; 0],
}
#[allow(
    clippy::absurd_extreme_comparisons,
    clippy::excessive_precision,
    clippy::manual_range_contains,
    clippy::unnecessary_cast,
    clippy::useless_conversion,
    unused_comparisons,
    unused_variables,
)]
#[allow(dead_code)]
impl EkWatchdog {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(StandardId::new(0x0).unwrap());
    pub const MESSAGE_SIZE: usize = 0;
    /// Constructs a new `EK_watchdog` message from values.
    pub fn new() -> Result<Self, CanError> {
        let res = Self { raw: [0x00; 0] };
        Ok(res)
    }
    /// Returns the raw `EK_watchdog` message payload.
    pub fn raw(&self) -> &[u8; 0] {
        &self.raw
    }
}
impl core::convert::TryFrom<&[u8]> for EkWatchdog {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 0 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 0];
        raw.copy_from_slice(&payload[..0]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for EkWatchdog {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        unimplemented!()
    }
    fn is_extended(&self) -> bool {
        match self.id() {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for EkWatchdog {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("EkWatchdog").finish()
        } else {
            f.debug_tuple("EkWatchdog").field(&self.raw).finish()
        }
    }
}
/// EK_module_started
///
/// - Standard ID: 2 (0x2)
/// - Size: 2 bytes
///
/// Периодически рассылается контроллером
#[derive(Clone, Copy)]
pub struct EkModuleStarted {
    raw: [u8; 2],
}
#[allow(
    clippy::absurd_extreme_comparisons,
    clippy::excessive_precision,
    clippy::manual_range_contains,
    clippy::unnecessary_cast,
    clippy::useless_conversion,
    unused_comparisons,
    unused_variables,
)]
#[allow(dead_code)]
impl EkModuleStarted {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(StandardId::new(0x2).unwrap());
    pub const MESSAGE_SIZE: usize = 2;
    pub const MODULE_ADDRESS_MIN: u8 = 0_u8;
    pub const MODULE_ADDRESS_MAX: u8 = 15_u8;
    pub const MODULE_TYPE_MIN: u8 = 0_u8;
    pub const MODULE_TYPE_MAX: u8 = 63_u8;
    /// Constructs a new `EK_module_started` message from values.
    pub fn new(
        module_address: u8,
        module_type: EkModuleStartedModuleType,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 2] };
        res.set_module_address(module_address)?;
        res.set_module_type(module_type)?;
        Ok(res)
    }
    /// Returns the raw `EK_module_started` message payload.
    pub fn raw(&self) -> &[u8; 2] {
        &self.raw
    }
    /// Returns the value of `module_address`.
    ///
    /// - Min: 0
    /// - Max: 15
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_address(&self) -> u8 {
        self.module_address_raw_val()
    }
    /// Returns the raw value of `module_address`.
    ///
    /// - Start bit: 0
    /// - Signal size: 4 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_address_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[0..4].load_le::<u8>()
    }
    /// Sets the raw value of `module_address`.
    #[inline(always)]
    pub fn set_module_address_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[0..4].store_le(value);
    }
    /// Sets the value of `module_address`.
    #[inline(always)]
    pub fn set_module_address(&mut self, value: u8) -> Result<(), CanError> {
        if value < 0_u8 || 15_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: EkModuleStarted::MESSAGE_ID,
            });
        }
        self.raw.view_bits_mut::<Lsb0>()[0..4].store_le(value);
        Ok(())
    }
    /// Returns the value of `module_type`.
    ///
    /// - Min: 0
    /// - Max: 63
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn module_type(&self) -> EkModuleStartedModuleType {
        let signal = self.raw.view_bits::<Lsb0>()[8..16].load_le::<u8>();
        match signal {
            0 => EkModuleStartedModuleType::EkcpLlp,
            1 => EkModuleStartedModuleType::EkioAit,
            2 => EkModuleStartedModuleType::EkioAiw,
            _ => EkModuleStartedModuleType::_Other(self.module_type_phys_val()),
        }
    }
    #[inline(always)]
    fn module_type_phys_val(&self) -> u8 {
        self.module_type_raw_val()
    }
    /// Returns the raw value of `module_type`.
    ///
    /// - Start bit: 8
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_type_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[8..16].load_le::<u8>()
    }
    /// Sets the raw value of `module_type`.
    #[inline(always)]
    pub fn set_module_type_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[8..16].store_le(value);
    }
    /// Sets the value of `module_type`.
    #[inline(always)]
    pub fn set_module_type(
        &mut self,
        value: EkModuleStartedModuleType,
    ) -> Result<(), CanError> {
        let value = u8::from(value);
        if value < 0_u8 || 63_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: EkModuleStarted::MESSAGE_ID,
            });
        }
        self.raw.view_bits_mut::<Lsb0>()[8..16].store_le(value);
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for EkModuleStarted {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 2 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 2];
        raw.copy_from_slice(&payload[..2]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for EkModuleStarted {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        unimplemented!()
    }
    fn is_extended(&self) -> bool {
        match self.id() {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for EkModuleStarted {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("EkModuleStarted")
                .field("module_address", &self.module_address())
                .field("module_type", &self.module_type())
                .finish()
        } else {
            f.debug_tuple("EkModuleStarted").field(&self.raw).finish()
        }
    }
}
/// Defined values for module_type
#[allow(
    clippy::absurd_extreme_comparisons,
    clippy::excessive_precision,
    clippy::manual_range_contains,
    clippy::unnecessary_cast,
    clippy::useless_conversion,
    unused_comparisons,
    unused_variables,
)]
#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq)]
#[derive(Debug)]
pub enum EkModuleStartedModuleType {
    EkcpLlp,
    EkioAit,
    EkioAiw,
    _Other(u8),
}
impl From<EkModuleStartedModuleType> for u8 {
    fn from(val: EkModuleStartedModuleType) -> u8 {
        match val {
            EkModuleStartedModuleType::EkcpLlp => 0,
            EkModuleStartedModuleType::EkioAit => 1,
            EkModuleStartedModuleType::EkioAiw => 2,
            EkModuleStartedModuleType::_Other(x) => x,
        }
    }
}
/// EK_IO_AIT_module_status
///
/// - Standard ID: 48 (0x30)
/// - Size: 8 bytes
///
/// Статус модуля
#[derive(Clone, Copy)]
pub struct EkIoAitModuleStatus {
    raw: [u8; 8],
}
#[allow(
    clippy::absurd_extreme_comparisons,
    clippy::excessive_precision,
    clippy::manual_range_contains,
    clippy::unnecessary_cast,
    clippy::useless_conversion,
    unused_comparisons,
    unused_variables,
)]
#[allow(dead_code)]
impl EkIoAitModuleStatus {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x30).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 8;
    pub const MODULE_ADDRESS_MIN: u8 = 0_u8;
    pub const MODULE_ADDRESS_MAX: u8 = 15_u8;
    pub const ADS1115_0_RESPONSE_ERR_COUNT_MIN: u8 = 0_u8;
    pub const ADS1115_0_RESPONSE_ERR_COUNT_MAX: u8 = 15_u8;
    pub const TMP75_RESPONSE_ERR_COUNT_MIN: u8 = 0_u8;
    pub const TMP75_RESPONSE_ERR_COUNT_MAX: u8 = 15_u8;
    /// Constructs a new `EK_IO_AIT_module_status` message from values.
    pub fn new(
        module_address: u8,
        ads1115_0_init_completed: bool,
        ads1115_1_init_completed: bool,
        ads1115_2_init_completed: bool,
        ads1115_3_init_completed: bool,
        tmp75_init_completed: bool,
        mcp23017_init_completed: bool,
        ads1115_0_response_err_count: u8,
        tmp75_response_err_count: u8,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 8] };
        res.set_module_address(module_address)?;
        res.set_ads1115_0_init_completed(ads1115_0_init_completed)?;
        res.set_ads1115_1_init_completed(ads1115_1_init_completed)?;
        res.set_ads1115_2_init_completed(ads1115_2_init_completed)?;
        res.set_ads1115_3_init_completed(ads1115_3_init_completed)?;
        res.set_tmp75_init_completed(tmp75_init_completed)?;
        res.set_mcp23017_init_completed(mcp23017_init_completed)?;
        res.set_ads1115_0_response_err_count(ads1115_0_response_err_count)?;
        res.set_tmp75_response_err_count(tmp75_response_err_count)?;
        Ok(res)
    }
    /// Returns the raw `EK_IO_AIT_module_status` message payload.
    pub fn raw(&self) -> &[u8; 8] {
        &self.raw
    }
    /// Returns the value of `module_address`.
    ///
    /// Адрес_модуля
    ///
    /// - Min: 0
    /// - Max: 15
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_address(&self) -> u8 {
        self.module_address_raw_val()
    }
    /// Returns the raw value of `module_address`.
    ///
    /// - Start bit: 0
    /// - Signal size: 4 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_address_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[0..4].load_le::<u8>()
    }
    /// Sets the raw value of `module_address`.
    #[inline(always)]
    pub fn set_module_address_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[0..4].store_le(value);
    }
    /// Sets the value of `module_address`.
    #[inline(always)]
    pub fn set_module_address(&mut self, value: u8) -> Result<(), CanError> {
        if value < 0_u8 || 15_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: EkIoAitModuleStatus::MESSAGE_ID,
            });
        }
        self.raw.view_bits_mut::<Lsb0>()[0..4].store_le(value);
        Ok(())
    }
    /// Returns the value of `ads1115_0_init_completed`.
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn ads1115_0_init_completed(&self) -> bool {
        self.ads1115_0_init_completed_raw_val() == 1
    }
    /// Returns the raw value of `ads1115_0_init_completed`.
    ///
    /// - Start bit: 8
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ads1115_0_init_completed_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[8..9].load_le::<u8>()
    }
    /// Sets the raw value of `ads1115_0_init_completed`.
    #[inline(always)]
    pub fn set_ads1115_0_init_completed_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[8..9].store_le(value);
    }
    /// Sets the value of `ads1115_0_init_completed`.
    #[inline(always)]
    pub fn set_ads1115_0_init_completed(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[8..9].store_le(value);
        Ok(())
    }
    /// Returns the value of `ads1115_1_init_completed`.
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn ads1115_1_init_completed(&self) -> bool {
        self.ads1115_1_init_completed_raw_val() == 1
    }
    /// Returns the raw value of `ads1115_1_init_completed`.
    ///
    /// - Start bit: 9
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ads1115_1_init_completed_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[9..10].load_le::<u8>()
    }
    /// Sets the raw value of `ads1115_1_init_completed`.
    #[inline(always)]
    pub fn set_ads1115_1_init_completed_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[9..10].store_le(value);
    }
    /// Sets the value of `ads1115_1_init_completed`.
    #[inline(always)]
    pub fn set_ads1115_1_init_completed(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[9..10].store_le(value);
        Ok(())
    }
    /// Returns the value of `ads1115_2_init_completed`.
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn ads1115_2_init_completed(&self) -> bool {
        self.ads1115_2_init_completed_raw_val() == 1
    }
    /// Returns the raw value of `ads1115_2_init_completed`.
    ///
    /// - Start bit: 10
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ads1115_2_init_completed_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[10..11].load_le::<u8>()
    }
    /// Sets the raw value of `ads1115_2_init_completed`.
    #[inline(always)]
    pub fn set_ads1115_2_init_completed_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[10..11].store_le(value);
    }
    /// Sets the value of `ads1115_2_init_completed`.
    #[inline(always)]
    pub fn set_ads1115_2_init_completed(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[10..11].store_le(value);
        Ok(())
    }
    /// Returns the value of `ads1115_3_init_completed`.
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn ads1115_3_init_completed(&self) -> bool {
        self.ads1115_3_init_completed_raw_val() == 1
    }
    /// Returns the raw value of `ads1115_3_init_completed`.
    ///
    /// - Start bit: 11
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ads1115_3_init_completed_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[11..12].load_le::<u8>()
    }
    /// Sets the raw value of `ads1115_3_init_completed`.
    #[inline(always)]
    pub fn set_ads1115_3_init_completed_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[11..12].store_le(value);
    }
    /// Sets the value of `ads1115_3_init_completed`.
    #[inline(always)]
    pub fn set_ads1115_3_init_completed(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[11..12].store_le(value);
        Ok(())
    }
    /// Returns the value of `tmp75_init_completed`.
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn tmp75_init_completed(&self) -> bool {
        self.tmp75_init_completed_raw_val() == 1
    }
    /// Returns the raw value of `tmp75_init_completed`.
    ///
    /// - Start bit: 12
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn tmp75_init_completed_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[12..13].load_le::<u8>()
    }
    /// Sets the raw value of `tmp75_init_completed`.
    #[inline(always)]
    pub fn set_tmp75_init_completed_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[12..13].store_le(value);
    }
    /// Sets the value of `tmp75_init_completed`.
    #[inline(always)]
    pub fn set_tmp75_init_completed(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[12..13].store_le(value);
        Ok(())
    }
    /// Returns the value of `mcp23017_init_completed`.
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn mcp23017_init_completed(&self) -> bool {
        self.mcp23017_init_completed_raw_val() == 1
    }
    /// Returns the raw value of `mcp23017_init_completed`.
    ///
    /// - Start bit: 13
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn mcp23017_init_completed_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[13..14].load_le::<u8>()
    }
    /// Sets the raw value of `mcp23017_init_completed`.
    #[inline(always)]
    pub fn set_mcp23017_init_completed_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[13..14].store_le(value);
    }
    /// Sets the value of `mcp23017_init_completed`.
    #[inline(always)]
    pub fn set_mcp23017_init_completed(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[13..14].store_le(value);
        Ok(())
    }
    /// Returns the value of `ads1115_0_response_err_count`.
    ///
    /// - Min: 0
    /// - Max: 15
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn ads1115_0_response_err_count(&self) -> u8 {
        self.ads1115_0_response_err_count_raw_val()
    }
    /// Returns the raw value of `ads1115_0_response_err_count`.
    ///
    /// - Start bit: 16
    /// - Signal size: 4 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ads1115_0_response_err_count_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[16..20].load_le::<u8>()
    }
    /// Sets the raw value of `ads1115_0_response_err_count`.
    #[inline(always)]
    pub fn set_ads1115_0_response_err_count_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[16..20].store_le(value);
    }
    /// Sets the value of `ads1115_0_response_err_count`.
    #[inline(always)]
    pub fn set_ads1115_0_response_err_count(
        &mut self,
        value: u8,
    ) -> Result<(), CanError> {
        if value < 0_u8 || 15_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: EkIoAitModuleStatus::MESSAGE_ID,
            });
        }
        self.raw.view_bits_mut::<Lsb0>()[16..20].store_le(value);
        Ok(())
    }
    /// Returns the value of `tmp75_response_err_count`.
    ///
    /// - Min: 0
    /// - Max: 15
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn tmp75_response_err_count(&self) -> u8 {
        self.tmp75_response_err_count_raw_val()
    }
    /// Returns the raw value of `tmp75_response_err_count`.
    ///
    /// - Start bit: 20
    /// - Signal size: 4 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn tmp75_response_err_count_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[20..24].load_le::<u8>()
    }
    /// Sets the raw value of `tmp75_response_err_count`.
    #[inline(always)]
    pub fn set_tmp75_response_err_count_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[20..24].store_le(value);
    }
    /// Sets the value of `tmp75_response_err_count`.
    #[inline(always)]
    pub fn set_tmp75_response_err_count(&mut self, value: u8) -> Result<(), CanError> {
        if value < 0_u8 || 15_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: EkIoAitModuleStatus::MESSAGE_ID,
            });
        }
        self.raw.view_bits_mut::<Lsb0>()[20..24].store_le(value);
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for EkIoAitModuleStatus {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 8 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 8];
        raw.copy_from_slice(&payload[..8]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for EkIoAitModuleStatus {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        unimplemented!()
    }
    fn is_extended(&self) -> bool {
        match self.id() {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for EkIoAitModuleStatus {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("EkIoAitModuleStatus")
                .field("module_address", &self.module_address())
                .field("ads1115_0_init_completed", &self.ads1115_0_init_completed())
                .field("ads1115_1_init_completed", &self.ads1115_1_init_completed())
                .field("ads1115_2_init_completed", &self.ads1115_2_init_completed())
                .field("ads1115_3_init_completed", &self.ads1115_3_init_completed())
                .field("tmp75_init_completed", &self.tmp75_init_completed())
                .field("mcp23017_init_completed", &self.mcp23017_init_completed())
                .field(
                    "ads1115_0_response_err_count",
                    &self.ads1115_0_response_err_count(),
                )
                .field("tmp75_response_err_count", &self.tmp75_response_err_count())
                .finish()
        } else {
            f.debug_tuple("EkIoAitModuleStatus").field(&self.raw).finish()
        }
    }
}
/// EK_IO_AIT_channel_status
///
/// - Standard ID: 49 (0x31)
/// - Size: 8 bytes
///
/// Показания отдельного канала
#[derive(Clone, Copy)]
pub struct EkIoAitChannelStatus {
    raw: [u8; 8],
}
#[allow(
    clippy::absurd_extreme_comparisons,
    clippy::excessive_precision,
    clippy::manual_range_contains,
    clippy::unnecessary_cast,
    clippy::useless_conversion,
    unused_comparisons,
    unused_variables,
)]
#[allow(dead_code)]
impl EkIoAitChannelStatus {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x31).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 8;
    pub const MODULE_ADDRESS_MIN: u8 = 0_u8;
    pub const MODULE_ADDRESS_MAX: u8 = 15_u8;
    pub const CHANNEL_NUMBER_MIN: u8 = 0_u8;
    pub const CHANNEL_NUMBER_MAX: u8 = 15_u8;
    pub const TC_TYPE_MIN: u8 = 0_u8;
    pub const TC_TYPE_MAX: u8 = 15_u8;
    pub const TEMPERATURE_MIN: f32 = -300_f32;
    pub const TEMPERATURE_MAX: f32 = 2000_f32;
    pub const VOLTAGE_MIN: f32 = -10_f32;
    pub const VOLTAGE_MAX: f32 = 80_f32;
    pub const TEMPERATURE_COLD_JUNCTION_MIN: f32 = -40_f32;
    pub const TEMPERATURE_COLD_JUNCTION_MAX: f32 = 100_f32;
    /// Constructs a new `EK_IO_AIT_channel_status` message from values.
    pub fn new(
        module_address: u8,
        channel_number: u8,
        tc_type: EkIoAitChannelStatusTcType,
        temperature: f32,
        voltage: f32,
        temperature_cold_junction: f32,
        out_of_range: bool,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 8] };
        res.set_module_address(module_address)?;
        res.set_channel_number(channel_number)?;
        res.set_tc_type(tc_type)?;
        res.set_temperature(temperature)?;
        res.set_voltage(voltage)?;
        res.set_temperature_cold_junction(temperature_cold_junction)?;
        res.set_out_of_range(out_of_range)?;
        Ok(res)
    }
    /// Returns the raw `EK_IO_AIT_channel_status` message payload.
    pub fn raw(&self) -> &[u8; 8] {
        &self.raw
    }
    /// Returns the value of `module_address`.
    ///
    /// Адрес_модуля
    ///
    /// - Min: 0
    /// - Max: 15
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_address(&self) -> u8 {
        self.module_address_raw_val()
    }
    /// Returns the raw value of `module_address`.
    ///
    /// - Start bit: 0
    /// - Signal size: 4 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_address_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[0..4].load_le::<u8>()
    }
    /// Sets the raw value of `module_address`.
    #[inline(always)]
    pub fn set_module_address_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[0..4].store_le(value);
    }
    /// Sets the value of `module_address`.
    #[inline(always)]
    pub fn set_module_address(&mut self, value: u8) -> Result<(), CanError> {
        if value < 0_u8 || 15_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: EkIoAitChannelStatus::MESSAGE_ID,
            });
        }
        self.raw.view_bits_mut::<Lsb0>()[0..4].store_le(value);
        Ok(())
    }
    /// Returns the value of `channel_number`.
    ///
    /// - Min: 0
    /// - Max: 15
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn channel_number(&self) -> u8 {
        self.channel_number_raw_val()
    }
    /// Returns the raw value of `channel_number`.
    ///
    /// - Start bit: 4
    /// - Signal size: 4 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn channel_number_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[4..8].load_le::<u8>()
    }
    /// Sets the raw value of `channel_number`.
    #[inline(always)]
    pub fn set_channel_number_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[4..8].store_le(value);
    }
    /// Sets the value of `channel_number`.
    #[inline(always)]
    pub fn set_channel_number(&mut self, value: u8) -> Result<(), CanError> {
        if value < 0_u8 || 15_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: EkIoAitChannelStatus::MESSAGE_ID,
            });
        }
        self.raw.view_bits_mut::<Lsb0>()[4..8].store_le(value);
        Ok(())
    }
    /// Returns the value of `tc_type`.
    ///
    /// Тип_термопары
    ///
    /// - Min: 0
    /// - Max: 15
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn tc_type(&self) -> EkIoAitChannelStatusTcType {
        let signal = self.raw.view_bits::<Lsb0>()[8..12].load_le::<u8>();
        match signal {
            0 => EkIoAitChannelStatusTcType::K,
            1 => EkIoAitChannelStatusTcType::J,
            2 => EkIoAitChannelStatusTcType::N,
            3 => EkIoAitChannelStatusTcType::R,
            4 => EkIoAitChannelStatusTcType::S,
            5 => EkIoAitChannelStatusTcType::B,
            6 => EkIoAitChannelStatusTcType::T,
            7 => EkIoAitChannelStatusTcType::E,
            _ => EkIoAitChannelStatusTcType::_Other(self.tc_type_phys_val()),
        }
    }
    #[inline(always)]
    fn tc_type_phys_val(&self) -> u8 {
        self.tc_type_raw_val()
    }
    /// Returns the raw value of `tc_type`.
    ///
    /// - Start bit: 8
    /// - Signal size: 4 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn tc_type_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[8..12].load_le::<u8>()
    }
    /// Sets the raw value of `tc_type`.
    #[inline(always)]
    pub fn set_tc_type_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[8..12].store_le(value);
    }
    /// Sets the value of `tc_type`.
    #[inline(always)]
    pub fn set_tc_type(
        &mut self,
        value: EkIoAitChannelStatusTcType,
    ) -> Result<(), CanError> {
        let value = u8::from(value);
        if value < 0_u8 || 15_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: EkIoAitChannelStatus::MESSAGE_ID,
            });
        }
        self.raw.view_bits_mut::<Lsb0>()[8..12].store_le(value);
        Ok(())
    }
    /// Returns the value of `temperature`.
    ///
    /// - Min: -300
    /// - Max: 2000
    /// - Unit: "℃"
    /// - Receivers: Vector__XXX
    /// - Factor: 0.01
    /// - Offset: -300
    #[inline(always)]
    pub fn temperature(&self) -> f32 {
        let signal = self.raw.view_bits::<Lsb0>()[12..30].load_le::<u32>();
        let factor = 0.01_f32;
        let offset = -300_f32;
        (signal as f32) * factor + offset
    }
    /// Returns the raw value of `temperature`.
    ///
    /// - Start bit: 12
    /// - Signal size: 18 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn temperature_raw_val(&self) -> u32 {
        self.raw.view_bits::<Lsb0>()[12..30].load_le::<u32>()
    }
    /// Sets the raw value of `temperature`.
    #[inline(always)]
    pub fn set_temperature_raw_val(&mut self, value: u32) {
        self.raw.view_bits_mut::<Lsb0>()[12..30].store_le(value);
    }
    /// Sets the value of `temperature`.
    #[inline(always)]
    pub fn set_temperature(&mut self, value: f32) -> Result<(), CanError> {
        if value < -300_f32 || 2000_f32 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: EkIoAitChannelStatus::MESSAGE_ID,
            });
        }
        let factor = 0.01_f32;
        let offset = -300_f32;
        let value = ((value - offset) / factor) as u32;
        self.raw.view_bits_mut::<Lsb0>()[12..30].store_le(value);
        Ok(())
    }
    /// Returns the value of `voltage`.
    ///
    /// - Min: -10
    /// - Max: 80
    /// - Unit: "V"
    /// - Receivers: Vector__XXX
    /// - Factor: 0.001
    /// - Offset: -10
    #[inline(always)]
    pub fn voltage(&self) -> f32 {
        let signal = self.raw.view_bits::<Lsb0>()[30..47].load_le::<u32>();
        let factor = 0.001_f32;
        let offset = -10_f32;
        (signal as f32) * factor + offset
    }
    /// Returns the raw value of `voltage`.
    ///
    /// - Start bit: 30
    /// - Signal size: 17 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn voltage_raw_val(&self) -> u32 {
        self.raw.view_bits::<Lsb0>()[30..47].load_le::<u32>()
    }
    /// Sets the raw value of `voltage`.
    #[inline(always)]
    pub fn set_voltage_raw_val(&mut self, value: u32) {
        self.raw.view_bits_mut::<Lsb0>()[30..47].store_le(value);
    }
    /// Sets the value of `voltage`.
    #[inline(always)]
    pub fn set_voltage(&mut self, value: f32) -> Result<(), CanError> {
        if value < -10_f32 || 80_f32 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: EkIoAitChannelStatus::MESSAGE_ID,
            });
        }
        let factor = 0.001_f32;
        let offset = -10_f32;
        let value = ((value - offset) / factor) as u32;
        self.raw.view_bits_mut::<Lsb0>()[30..47].store_le(value);
        Ok(())
    }
    /// Returns the value of `temperature_cold_junction`.
    ///
    /// - Min: -40
    /// - Max: 100
    /// - Unit: "℃"
    /// - Receivers: Vector__XXX
    /// - Factor: 0.1
    /// - Offset: -40
    #[inline(always)]
    pub fn temperature_cold_junction(&self) -> f32 {
        let signal = self.raw.view_bits::<Lsb0>()[47..58].load_le::<u16>();
        let factor = 0.1_f32;
        let offset = -40_f32;
        (signal as f32) * factor + offset
    }
    /// Returns the raw value of `temperature_cold_junction`.
    ///
    /// - Start bit: 47
    /// - Signal size: 11 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn temperature_cold_junction_raw_val(&self) -> u16 {
        self.raw.view_bits::<Lsb0>()[47..58].load_le::<u16>()
    }
    /// Sets the raw value of `temperature_cold_junction`.
    #[inline(always)]
    pub fn set_temperature_cold_junction_raw_val(&mut self, value: u16) {
        self.raw.view_bits_mut::<Lsb0>()[47..58].store_le(value);
    }
    /// Sets the value of `temperature_cold_junction`.
    #[inline(always)]
    pub fn set_temperature_cold_junction(&mut self, value: f32) -> Result<(), CanError> {
        if value < -40_f32 || 100_f32 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: EkIoAitChannelStatus::MESSAGE_ID,
            });
        }
        let factor = 0.1_f32;
        let offset = -40_f32;
        let value = ((value - offset) / factor) as u16;
        self.raw.view_bits_mut::<Lsb0>()[47..58].store_le(value);
        Ok(())
    }
    /// Returns the value of `out_of_range`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn out_of_range(&self) -> bool {
        self.out_of_range_raw_val() == 1
    }
    /// Returns the raw value of `out_of_range`.
    ///
    /// - Start bit: 58
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn out_of_range_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[58..59].load_le::<u8>()
    }
    /// Sets the raw value of `out_of_range`.
    #[inline(always)]
    pub fn set_out_of_range_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[58..59].store_le(value);
    }
    /// Sets the value of `out_of_range`.
    #[inline(always)]
    pub fn set_out_of_range(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[58..59].store_le(value);
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for EkIoAitChannelStatus {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 8 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 8];
        raw.copy_from_slice(&payload[..8]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for EkIoAitChannelStatus {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        unimplemented!()
    }
    fn is_extended(&self) -> bool {
        match self.id() {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for EkIoAitChannelStatus {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("EkIoAitChannelStatus")
                .field("module_address", &self.module_address())
                .field("channel_number", &self.channel_number())
                .field("tc_type", &self.tc_type())
                .field("temperature", &self.temperature())
                .field("voltage", &self.voltage())
                .field("temperature_cold_junction", &self.temperature_cold_junction())
                .field("out_of_range", &self.out_of_range())
                .finish()
        } else {
            f.debug_tuple("EkIoAitChannelStatus").field(&self.raw).finish()
        }
    }
}
/// Defined values for tc_type
#[allow(
    clippy::absurd_extreme_comparisons,
    clippy::excessive_precision,
    clippy::manual_range_contains,
    clippy::unnecessary_cast,
    clippy::useless_conversion,
    unused_comparisons,
    unused_variables,
)]
#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq)]
#[derive(Debug)]
pub enum EkIoAitChannelStatusTcType {
    K,
    J,
    N,
    R,
    S,
    B,
    T,
    E,
    _Other(u8),
}
impl From<EkIoAitChannelStatusTcType> for u8 {
    fn from(val: EkIoAitChannelStatusTcType) -> u8 {
        match val {
            EkIoAitChannelStatusTcType::K => 0,
            EkIoAitChannelStatusTcType::J => 1,
            EkIoAitChannelStatusTcType::N => 2,
            EkIoAitChannelStatusTcType::R => 3,
            EkIoAitChannelStatusTcType::S => 4,
            EkIoAitChannelStatusTcType::B => 5,
            EkIoAitChannelStatusTcType::T => 6,
            EkIoAitChannelStatusTcType::E => 7,
            EkIoAitChannelStatusTcType::_Other(x) => x,
        }
    }
}
/// EK_IO_AIW_module_status
///
/// - Standard ID: 50 (0x32)
/// - Size: 2 bytes
///
/// Статус модуля
#[derive(Clone, Copy)]
pub struct EkIoAiwModuleStatus {
    raw: [u8; 2],
}
#[allow(
    clippy::absurd_extreme_comparisons,
    clippy::excessive_precision,
    clippy::manual_range_contains,
    clippy::unnecessary_cast,
    clippy::useless_conversion,
    unused_comparisons,
    unused_variables,
)]
#[allow(dead_code)]
impl EkIoAiwModuleStatus {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x32).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 2;
    pub const MODULE_ADDRESS_MIN: u8 = 0_u8;
    pub const MODULE_ADDRESS_MAX: u8 = 15_u8;
    pub const TEMPERATURE_MIN: f32 = -50_f32;
    pub const TEMPERATURE_MAX: f32 = 150_f32;
    /// Constructs a new `EK_IO_AIW_module_status` message from values.
    pub fn new(module_address: u8, temperature: f32) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 2] };
        res.set_module_address(module_address)?;
        res.set_temperature(temperature)?;
        Ok(res)
    }
    /// Returns the raw `EK_IO_AIW_module_status` message payload.
    pub fn raw(&self) -> &[u8; 2] {
        &self.raw
    }
    /// Returns the value of `module_address`.
    ///
    /// Адрес_модуля
    ///
    /// - Min: 0
    /// - Max: 15
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_address(&self) -> u8 {
        self.module_address_raw_val()
    }
    /// Returns the raw value of `module_address`.
    ///
    /// - Start bit: 0
    /// - Signal size: 4 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_address_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[0..4].load_le::<u8>()
    }
    /// Sets the raw value of `module_address`.
    #[inline(always)]
    pub fn set_module_address_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[0..4].store_le(value);
    }
    /// Sets the value of `module_address`.
    #[inline(always)]
    pub fn set_module_address(&mut self, value: u8) -> Result<(), CanError> {
        if value < 0_u8 || 15_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: EkIoAiwModuleStatus::MESSAGE_ID,
            });
        }
        self.raw.view_bits_mut::<Lsb0>()[0..4].store_le(value);
        Ok(())
    }
    /// Returns the value of `temperature`.
    ///
    /// Температура_AD7193
    ///
    /// - Min: -50
    /// - Max: 150
    /// - Unit: "℃"
    /// - Receivers: Vector__XXX
    /// - Factor: 0.1
    /// - Offset: -50
    #[inline(always)]
    pub fn temperature(&self) -> f32 {
        let signal = self.raw.view_bits::<Lsb0>()[4..15].load_le::<u16>();
        let factor = 0.1_f32;
        let offset = -50_f32;
        (signal as f32) * factor + offset
    }
    /// Returns the raw value of `temperature`.
    ///
    /// - Start bit: 4
    /// - Signal size: 11 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn temperature_raw_val(&self) -> u16 {
        self.raw.view_bits::<Lsb0>()[4..15].load_le::<u16>()
    }
    /// Sets the raw value of `temperature`.
    #[inline(always)]
    pub fn set_temperature_raw_val(&mut self, value: u16) {
        self.raw.view_bits_mut::<Lsb0>()[4..15].store_le(value);
    }
    /// Sets the value of `temperature`.
    #[inline(always)]
    pub fn set_temperature(&mut self, value: f32) -> Result<(), CanError> {
        if value < -50_f32 || 150_f32 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: EkIoAiwModuleStatus::MESSAGE_ID,
            });
        }
        let factor = 0.1_f32;
        let offset = -50_f32;
        let value = ((value - offset) / factor) as u16;
        self.raw.view_bits_mut::<Lsb0>()[4..15].store_le(value);
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for EkIoAiwModuleStatus {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 2 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 2];
        raw.copy_from_slice(&payload[..2]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for EkIoAiwModuleStatus {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        unimplemented!()
    }
    fn is_extended(&self) -> bool {
        match self.id() {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for EkIoAiwModuleStatus {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("EkIoAiwModuleStatus")
                .field("module_address", &self.module_address())
                .field("temperature", &self.temperature())
                .finish()
        } else {
            f.debug_tuple("EkIoAiwModuleStatus").field(&self.raw).finish()
        }
    }
}
/// EK_IO_AIW_channel_status
///
/// - Standard ID: 51 (0x33)
/// - Size: 4 bytes
///
/// Показания отдельного канала
#[derive(Clone, Copy)]
pub struct EkIoAiwChannelStatus {
    raw: [u8; 4],
}
#[allow(
    clippy::absurd_extreme_comparisons,
    clippy::excessive_precision,
    clippy::manual_range_contains,
    clippy::unnecessary_cast,
    clippy::useless_conversion,
    unused_comparisons,
    unused_variables,
)]
#[allow(dead_code)]
impl EkIoAiwChannelStatus {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x33).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 4;
    pub const MODULE_ADDRESS_MIN: u8 = 0_u8;
    pub const MODULE_ADDRESS_MAX: u8 = 15_u8;
    pub const CHANNEL_NUMBER_MIN: u8 = 0_u8;
    pub const CHANNEL_NUMBER_MAX: u8 = 15_u8;
    pub const VALUE_MIN: f32 = -1_f32;
    pub const VALUE_MAX: f32 = 1_f32;
    /// Constructs a new `EK_IO_AIW_channel_status` message from values.
    pub fn new(
        module_address: u8,
        channel_number: u8,
        value: f32,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 4] };
        res.set_module_address(module_address)?;
        res.set_channel_number(channel_number)?;
        res.set_value(value)?;
        Ok(res)
    }
    /// Returns the raw `EK_IO_AIW_channel_status` message payload.
    pub fn raw(&self) -> &[u8; 4] {
        &self.raw
    }
    /// Returns the value of `module_address`.
    ///
    /// Адрес_модуля
    ///
    /// - Min: 0
    /// - Max: 15
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_address(&self) -> u8 {
        self.module_address_raw_val()
    }
    /// Returns the raw value of `module_address`.
    ///
    /// - Start bit: 0
    /// - Signal size: 4 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_address_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[0..4].load_le::<u8>()
    }
    /// Sets the raw value of `module_address`.
    #[inline(always)]
    pub fn set_module_address_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[0..4].store_le(value);
    }
    /// Sets the value of `module_address`.
    #[inline(always)]
    pub fn set_module_address(&mut self, value: u8) -> Result<(), CanError> {
        if value < 0_u8 || 15_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: EkIoAiwChannelStatus::MESSAGE_ID,
            });
        }
        self.raw.view_bits_mut::<Lsb0>()[0..4].store_le(value);
        Ok(())
    }
    /// Returns the value of `channel_number`.
    ///
    /// Номер_канала
    ///
    /// - Min: 0
    /// - Max: 15
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn channel_number(&self) -> u8 {
        self.channel_number_raw_val()
    }
    /// Returns the raw value of `channel_number`.
    ///
    /// - Start bit: 4
    /// - Signal size: 4 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn channel_number_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[4..8].load_le::<u8>()
    }
    /// Sets the raw value of `channel_number`.
    #[inline(always)]
    pub fn set_channel_number_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[4..8].store_le(value);
    }
    /// Sets the value of `channel_number`.
    #[inline(always)]
    pub fn set_channel_number(&mut self, value: u8) -> Result<(), CanError> {
        if value < 0_u8 || 15_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: EkIoAiwChannelStatus::MESSAGE_ID,
            });
        }
        self.raw.view_bits_mut::<Lsb0>()[4..8].store_le(value);
        Ok(())
    }
    /// Returns the value of `value`.
    ///
    /// - Min: -1
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 0.000001
    /// - Offset: -1
    #[inline(always)]
    pub fn value(&self) -> f32 {
        let signal = self.raw.view_bits::<Lsb0>()[8..32].load_le::<u32>();
        let factor = 0.000001_f32;
        let offset = -1_f32;
        (signal as f32) * factor + offset
    }
    /// Returns the raw value of `value`.
    ///
    /// - Start bit: 8
    /// - Signal size: 24 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn value_raw_val(&self) -> u32 {
        self.raw.view_bits::<Lsb0>()[8..32].load_le::<u32>()
    }
    /// Sets the raw value of `value`.
    #[inline(always)]
    pub fn set_value_raw_val(&mut self, value: u32) {
        self.raw.view_bits_mut::<Lsb0>()[8..32].store_le(value);
    }
    /// Sets the value of `value`.
    #[inline(always)]
    pub fn set_value(&mut self, value: f32) -> Result<(), CanError> {
        if value < -1_f32 || 1_f32 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: EkIoAiwChannelStatus::MESSAGE_ID,
            });
        }
        let factor = 0.000001_f32;
        let offset = -1_f32;
        let value = ((value - offset) / factor) as u32;
        self.raw.view_bits_mut::<Lsb0>()[8..32].store_le(value);
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for EkIoAiwChannelStatus {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 4 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 4];
        raw.copy_from_slice(&payload[..4]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for EkIoAiwChannelStatus {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        unimplemented!()
    }
    fn is_extended(&self) -> bool {
        match self.id() {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for EkIoAiwChannelStatus {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("EkIoAiwChannelStatus")
                .field("module_address", &self.module_address())
                .field("channel_number", &self.channel_number())
                .field("value", &self.value())
                .finish()
        } else {
            f.debug_tuple("EkIoAiwChannelStatus").field(&self.raw).finish()
        }
    }
}
/// EK_IO_AIV_status
///
/// - Standard ID: 64 (0x40)
/// - Size: 8 bytes
#[derive(Clone, Copy)]
pub struct EkIoAivStatus {
    raw: [u8; 8],
}
#[allow(
    clippy::absurd_extreme_comparisons,
    clippy::excessive_precision,
    clippy::manual_range_contains,
    clippy::unnecessary_cast,
    clippy::useless_conversion,
    unused_comparisons,
    unused_variables,
)]
#[allow(dead_code)]
impl EkIoAivStatus {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x40).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 8;
    pub const ADDRESS_MIN: u8 = 0_u8;
    pub const ADDRESS_MAX: u8 = 255_u8;
    pub const CHANNEL_MIN: u8 = 0_u8;
    pub const CHANNEL_MAX: u8 = 15_u8;
    pub const VALUE_MIN: f32 = -1_f32;
    pub const VALUE_MAX: f32 = 1_f32;
    /// Constructs a new `EK_IO_AIV_status` message from values.
    pub fn new(address: u8, channel: u8, value: f32) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 8] };
        res.set_address(address)?;
        res.set_channel(channel)?;
        res.set_value(value)?;
        Ok(res)
    }
    /// Returns the raw `EK_IO_AIV_status` message payload.
    pub fn raw(&self) -> &[u8; 8] {
        &self.raw
    }
    /// Returns the value of `address`.
    ///
    /// - Min: 0
    /// - Max: 255
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn address(&self) -> u8 {
        self.address_raw_val()
    }
    /// Returns the raw value of `address`.
    ///
    /// - Start bit: 0
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn address_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[0..8].load_le::<u8>()
    }
    /// Sets the raw value of `address`.
    #[inline(always)]
    pub fn set_address_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[0..8].store_le(value);
    }
    /// Sets the value of `address`.
    #[inline(always)]
    pub fn set_address(&mut self, value: u8) -> Result<(), CanError> {
        if value < 0_u8 || 255_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: EkIoAivStatus::MESSAGE_ID,
            });
        }
        self.raw.view_bits_mut::<Lsb0>()[0..8].store_le(value);
        Ok(())
    }
    /// Returns the value of `channel`.
    ///
    /// - Min: 0
    /// - Max: 15
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn channel(&self) -> u8 {
        self.channel_raw_val()
    }
    /// Returns the raw value of `channel`.
    ///
    /// - Start bit: 8
    /// - Signal size: 4 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn channel_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[8..12].load_le::<u8>()
    }
    /// Sets the raw value of `channel`.
    #[inline(always)]
    pub fn set_channel_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[8..12].store_le(value);
    }
    /// Sets the value of `channel`.
    #[inline(always)]
    pub fn set_channel(&mut self, value: u8) -> Result<(), CanError> {
        if value < 0_u8 || 15_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: EkIoAivStatus::MESSAGE_ID,
            });
        }
        self.raw.view_bits_mut::<Lsb0>()[8..12].store_le(value);
        Ok(())
    }
    /// Returns the value of `value`.
    ///
    /// - Min: -1
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 0.000001
    /// - Offset: -1
    #[inline(always)]
    pub fn value(&self) -> f32 {
        let signal = self.raw.view_bits::<Lsb0>()[16..48].load_le::<i32>();
        let factor = 0.000001_f32;
        let offset = -1_f32;
        (signal as f32) * factor + offset
    }
    /// Returns the raw value of `value`.
    ///
    /// - Start bit: 16
    /// - Signal size: 32 bits
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn value_raw_val(&self) -> i32 {
        self.raw.view_bits::<Lsb0>()[16..48].load_le::<i32>()
    }
    /// Sets the raw value of `value`.
    #[inline(always)]
    pub fn set_value_raw_val(&mut self, value: i32) {
        let value = u32::from_ne_bytes(value.to_ne_bytes());
        self.raw.view_bits_mut::<Lsb0>()[16..48].store_le(value);
    }
    /// Sets the value of `value`.
    #[inline(always)]
    pub fn set_value(&mut self, value: f32) -> Result<(), CanError> {
        if value < -1_f32 || 1_f32 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: EkIoAivStatus::MESSAGE_ID,
            });
        }
        let factor = 0.000001_f32;
        let offset = -1_f32;
        let value = ((value - offset) / factor) as i32;
        let value = u32::from_ne_bytes(value.to_ne_bytes());
        self.raw.view_bits_mut::<Lsb0>()[16..48].store_le(value);
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for EkIoAivStatus {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 8 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 8];
        raw.copy_from_slice(&payload[..8]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for EkIoAivStatus {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        unimplemented!()
    }
    fn is_extended(&self) -> bool {
        match self.id() {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for EkIoAivStatus {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("EkIoAivStatus")
                .field("address", &self.address())
                .field("channel", &self.channel())
                .field("value", &self.value())
                .finish()
        } else {
            f.debug_tuple("EkIoAivStatus").field(&self.raw).finish()
        }
    }
}
/// EK_IO_DI_status
///
/// - Standard ID: 80 (0x50)
/// - Size: 5 bytes
///
/// Состояние дискретных входов
#[derive(Clone, Copy)]
pub struct EkIoDiStatus {
    raw: [u8; 5],
}
#[allow(
    clippy::absurd_extreme_comparisons,
    clippy::excessive_precision,
    clippy::manual_range_contains,
    clippy::unnecessary_cast,
    clippy::useless_conversion,
    unused_comparisons,
    unused_variables,
)]
#[allow(dead_code)]
impl EkIoDiStatus {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x50).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 5;
    pub const MODULE_ADDRESS_MIN: u8 = 0_u8;
    pub const MODULE_ADDRESS_MAX: u8 = 15_u8;
    /// Constructs a new `EK_IO_DI_status` message from values.
    pub fn new(
        module_address: u8,
        ch00: bool,
        ch01: bool,
        ch02: bool,
        ch03: bool,
        ch04: bool,
        ch05: bool,
        ch06: bool,
        ch07: bool,
        ch08: bool,
        ch09: bool,
        ch10: bool,
        ch11: bool,
        ch12: bool,
        ch13: bool,
        ch14: bool,
        ch15: bool,
        ch16: bool,
        ch17: bool,
        ch18: bool,
        ch19: bool,
        ch20: bool,
        ch21: bool,
        ch22: bool,
        ch23: bool,
        ch24: bool,
        ch25: bool,
        ch26: bool,
        ch27: bool,
        ch28: bool,
        ch29: bool,
        ch30: bool,
        ch31: bool,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 5] };
        res.set_module_address(module_address)?;
        res.set_ch00(ch00)?;
        res.set_ch01(ch01)?;
        res.set_ch02(ch02)?;
        res.set_ch03(ch03)?;
        res.set_ch04(ch04)?;
        res.set_ch05(ch05)?;
        res.set_ch06(ch06)?;
        res.set_ch07(ch07)?;
        res.set_ch08(ch08)?;
        res.set_ch09(ch09)?;
        res.set_ch10(ch10)?;
        res.set_ch11(ch11)?;
        res.set_ch12(ch12)?;
        res.set_ch13(ch13)?;
        res.set_ch14(ch14)?;
        res.set_ch15(ch15)?;
        res.set_ch16(ch16)?;
        res.set_ch17(ch17)?;
        res.set_ch18(ch18)?;
        res.set_ch19(ch19)?;
        res.set_ch20(ch20)?;
        res.set_ch21(ch21)?;
        res.set_ch22(ch22)?;
        res.set_ch23(ch23)?;
        res.set_ch24(ch24)?;
        res.set_ch25(ch25)?;
        res.set_ch26(ch26)?;
        res.set_ch27(ch27)?;
        res.set_ch28(ch28)?;
        res.set_ch29(ch29)?;
        res.set_ch30(ch30)?;
        res.set_ch31(ch31)?;
        Ok(res)
    }
    /// Returns the raw `EK_IO_DI_status` message payload.
    pub fn raw(&self) -> &[u8; 5] {
        &self.raw
    }
    /// Returns the value of `module_address`.
    ///
    /// Адрес_модуля
    ///
    /// - Min: 0
    /// - Max: 15
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_address(&self) -> u8 {
        self.module_address_raw_val()
    }
    /// Returns the raw value of `module_address`.
    ///
    /// - Start bit: 0
    /// - Signal size: 4 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_address_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[0..4].load_le::<u8>()
    }
    /// Sets the raw value of `module_address`.
    #[inline(always)]
    pub fn set_module_address_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[0..4].store_le(value);
    }
    /// Sets the value of `module_address`.
    #[inline(always)]
    pub fn set_module_address(&mut self, value: u8) -> Result<(), CanError> {
        if value < 0_u8 || 15_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: EkIoDiStatus::MESSAGE_ID,
            });
        }
        self.raw.view_bits_mut::<Lsb0>()[0..4].store_le(value);
        Ok(())
    }
    /// Returns the value of `ch00`.
    ///
    /// Состояние_канала_CH00
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn ch00(&self) -> bool {
        self.ch00_raw_val() == 1
    }
    /// Returns the raw value of `ch00`.
    ///
    /// - Start bit: 8
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch00_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[8..9].load_le::<u8>()
    }
    /// Sets the raw value of `ch00`.
    #[inline(always)]
    pub fn set_ch00_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[8..9].store_le(value);
    }
    /// Sets the value of `ch00`.
    #[inline(always)]
    pub fn set_ch00(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[8..9].store_le(value);
        Ok(())
    }
    /// Returns the value of `ch01`.
    ///
    /// Состояние_канала_CH01
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn ch01(&self) -> bool {
        self.ch01_raw_val() == 1
    }
    /// Returns the raw value of `ch01`.
    ///
    /// - Start bit: 9
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch01_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[9..10].load_le::<u8>()
    }
    /// Sets the raw value of `ch01`.
    #[inline(always)]
    pub fn set_ch01_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[9..10].store_le(value);
    }
    /// Sets the value of `ch01`.
    #[inline(always)]
    pub fn set_ch01(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[9..10].store_le(value);
        Ok(())
    }
    /// Returns the value of `ch02`.
    ///
    /// Состояние_канала_CH02
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn ch02(&self) -> bool {
        self.ch02_raw_val() == 1
    }
    /// Returns the raw value of `ch02`.
    ///
    /// - Start bit: 10
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch02_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[10..11].load_le::<u8>()
    }
    /// Sets the raw value of `ch02`.
    #[inline(always)]
    pub fn set_ch02_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[10..11].store_le(value);
    }
    /// Sets the value of `ch02`.
    #[inline(always)]
    pub fn set_ch02(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[10..11].store_le(value);
        Ok(())
    }
    /// Returns the value of `ch03`.
    ///
    /// Состояние_канала_CH03
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn ch03(&self) -> bool {
        self.ch03_raw_val() == 1
    }
    /// Returns the raw value of `ch03`.
    ///
    /// - Start bit: 11
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch03_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[11..12].load_le::<u8>()
    }
    /// Sets the raw value of `ch03`.
    #[inline(always)]
    pub fn set_ch03_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[11..12].store_le(value);
    }
    /// Sets the value of `ch03`.
    #[inline(always)]
    pub fn set_ch03(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[11..12].store_le(value);
        Ok(())
    }
    /// Returns the value of `ch04`.
    ///
    /// Состояние_канала_CH04
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn ch04(&self) -> bool {
        self.ch04_raw_val() == 1
    }
    /// Returns the raw value of `ch04`.
    ///
    /// - Start bit: 12
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch04_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[12..13].load_le::<u8>()
    }
    /// Sets the raw value of `ch04`.
    #[inline(always)]
    pub fn set_ch04_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[12..13].store_le(value);
    }
    /// Sets the value of `ch04`.
    #[inline(always)]
    pub fn set_ch04(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[12..13].store_le(value);
        Ok(())
    }
    /// Returns the value of `ch05`.
    ///
    /// Состояние_канала_CH05
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn ch05(&self) -> bool {
        self.ch05_raw_val() == 1
    }
    /// Returns the raw value of `ch05`.
    ///
    /// - Start bit: 13
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch05_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[13..14].load_le::<u8>()
    }
    /// Sets the raw value of `ch05`.
    #[inline(always)]
    pub fn set_ch05_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[13..14].store_le(value);
    }
    /// Sets the value of `ch05`.
    #[inline(always)]
    pub fn set_ch05(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[13..14].store_le(value);
        Ok(())
    }
    /// Returns the value of `ch06`.
    ///
    /// Состояние_канала_CH06
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn ch06(&self) -> bool {
        self.ch06_raw_val() == 1
    }
    /// Returns the raw value of `ch06`.
    ///
    /// - Start bit: 14
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch06_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[14..15].load_le::<u8>()
    }
    /// Sets the raw value of `ch06`.
    #[inline(always)]
    pub fn set_ch06_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[14..15].store_le(value);
    }
    /// Sets the value of `ch06`.
    #[inline(always)]
    pub fn set_ch06(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[14..15].store_le(value);
        Ok(())
    }
    /// Returns the value of `ch07`.
    ///
    /// Состояние_канала_CH07
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn ch07(&self) -> bool {
        self.ch07_raw_val() == 1
    }
    /// Returns the raw value of `ch07`.
    ///
    /// - Start bit: 15
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch07_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[15..16].load_le::<u8>()
    }
    /// Sets the raw value of `ch07`.
    #[inline(always)]
    pub fn set_ch07_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[15..16].store_le(value);
    }
    /// Sets the value of `ch07`.
    #[inline(always)]
    pub fn set_ch07(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[15..16].store_le(value);
        Ok(())
    }
    /// Returns the value of `ch08`.
    ///
    /// Состояние_канала_CH08
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn ch08(&self) -> bool {
        self.ch08_raw_val() == 1
    }
    /// Returns the raw value of `ch08`.
    ///
    /// - Start bit: 16
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch08_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[16..17].load_le::<u8>()
    }
    /// Sets the raw value of `ch08`.
    #[inline(always)]
    pub fn set_ch08_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[16..17].store_le(value);
    }
    /// Sets the value of `ch08`.
    #[inline(always)]
    pub fn set_ch08(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[16..17].store_le(value);
        Ok(())
    }
    /// Returns the value of `ch09`.
    ///
    /// Состояние_канала_CH09
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn ch09(&self) -> bool {
        self.ch09_raw_val() == 1
    }
    /// Returns the raw value of `ch09`.
    ///
    /// - Start bit: 17
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch09_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[17..18].load_le::<u8>()
    }
    /// Sets the raw value of `ch09`.
    #[inline(always)]
    pub fn set_ch09_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[17..18].store_le(value);
    }
    /// Sets the value of `ch09`.
    #[inline(always)]
    pub fn set_ch09(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[17..18].store_le(value);
        Ok(())
    }
    /// Returns the value of `ch10`.
    ///
    /// Состояние_канала_CH10
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn ch10(&self) -> bool {
        self.ch10_raw_val() == 1
    }
    /// Returns the raw value of `ch10`.
    ///
    /// - Start bit: 18
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch10_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[18..19].load_le::<u8>()
    }
    /// Sets the raw value of `ch10`.
    #[inline(always)]
    pub fn set_ch10_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[18..19].store_le(value);
    }
    /// Sets the value of `ch10`.
    #[inline(always)]
    pub fn set_ch10(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[18..19].store_le(value);
        Ok(())
    }
    /// Returns the value of `ch11`.
    ///
    /// Состояние_канала_CH11
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn ch11(&self) -> bool {
        self.ch11_raw_val() == 1
    }
    /// Returns the raw value of `ch11`.
    ///
    /// - Start bit: 19
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch11_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[19..20].load_le::<u8>()
    }
    /// Sets the raw value of `ch11`.
    #[inline(always)]
    pub fn set_ch11_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[19..20].store_le(value);
    }
    /// Sets the value of `ch11`.
    #[inline(always)]
    pub fn set_ch11(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[19..20].store_le(value);
        Ok(())
    }
    /// Returns the value of `ch12`.
    ///
    /// Состояние_канала_CH12
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn ch12(&self) -> bool {
        self.ch12_raw_val() == 1
    }
    /// Returns the raw value of `ch12`.
    ///
    /// - Start bit: 20
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch12_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[20..21].load_le::<u8>()
    }
    /// Sets the raw value of `ch12`.
    #[inline(always)]
    pub fn set_ch12_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[20..21].store_le(value);
    }
    /// Sets the value of `ch12`.
    #[inline(always)]
    pub fn set_ch12(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[20..21].store_le(value);
        Ok(())
    }
    /// Returns the value of `ch13`.
    ///
    /// Состояние_канала_CH13
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn ch13(&self) -> bool {
        self.ch13_raw_val() == 1
    }
    /// Returns the raw value of `ch13`.
    ///
    /// - Start bit: 21
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch13_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[21..22].load_le::<u8>()
    }
    /// Sets the raw value of `ch13`.
    #[inline(always)]
    pub fn set_ch13_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[21..22].store_le(value);
    }
    /// Sets the value of `ch13`.
    #[inline(always)]
    pub fn set_ch13(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[21..22].store_le(value);
        Ok(())
    }
    /// Returns the value of `ch14`.
    ///
    /// Состояние_канала_CH14
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn ch14(&self) -> bool {
        self.ch14_raw_val() == 1
    }
    /// Returns the raw value of `ch14`.
    ///
    /// - Start bit: 22
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch14_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[22..23].load_le::<u8>()
    }
    /// Sets the raw value of `ch14`.
    #[inline(always)]
    pub fn set_ch14_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[22..23].store_le(value);
    }
    /// Sets the value of `ch14`.
    #[inline(always)]
    pub fn set_ch14(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[22..23].store_le(value);
        Ok(())
    }
    /// Returns the value of `ch15`.
    ///
    /// Состояние_канала_CH15
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn ch15(&self) -> bool {
        self.ch15_raw_val() == 1
    }
    /// Returns the raw value of `ch15`.
    ///
    /// - Start bit: 23
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch15_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[23..24].load_le::<u8>()
    }
    /// Sets the raw value of `ch15`.
    #[inline(always)]
    pub fn set_ch15_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[23..24].store_le(value);
    }
    /// Sets the value of `ch15`.
    #[inline(always)]
    pub fn set_ch15(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[23..24].store_le(value);
        Ok(())
    }
    /// Returns the value of `ch16`.
    ///
    /// Состояние_канала_CH16
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn ch16(&self) -> bool {
        self.ch16_raw_val() == 1
    }
    /// Returns the raw value of `ch16`.
    ///
    /// - Start bit: 24
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch16_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[24..25].load_le::<u8>()
    }
    /// Sets the raw value of `ch16`.
    #[inline(always)]
    pub fn set_ch16_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[24..25].store_le(value);
    }
    /// Sets the value of `ch16`.
    #[inline(always)]
    pub fn set_ch16(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[24..25].store_le(value);
        Ok(())
    }
    /// Returns the value of `ch17`.
    ///
    /// Состояние_канала_CH17
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn ch17(&self) -> bool {
        self.ch17_raw_val() == 1
    }
    /// Returns the raw value of `ch17`.
    ///
    /// - Start bit: 25
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch17_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[25..26].load_le::<u8>()
    }
    /// Sets the raw value of `ch17`.
    #[inline(always)]
    pub fn set_ch17_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[25..26].store_le(value);
    }
    /// Sets the value of `ch17`.
    #[inline(always)]
    pub fn set_ch17(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[25..26].store_le(value);
        Ok(())
    }
    /// Returns the value of `ch18`.
    ///
    /// Состояние_канала_CH18
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn ch18(&self) -> bool {
        self.ch18_raw_val() == 1
    }
    /// Returns the raw value of `ch18`.
    ///
    /// - Start bit: 26
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch18_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[26..27].load_le::<u8>()
    }
    /// Sets the raw value of `ch18`.
    #[inline(always)]
    pub fn set_ch18_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[26..27].store_le(value);
    }
    /// Sets the value of `ch18`.
    #[inline(always)]
    pub fn set_ch18(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[26..27].store_le(value);
        Ok(())
    }
    /// Returns the value of `ch19`.
    ///
    /// Состояние_канала_CH19
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn ch19(&self) -> bool {
        self.ch19_raw_val() == 1
    }
    /// Returns the raw value of `ch19`.
    ///
    /// - Start bit: 27
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch19_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[27..28].load_le::<u8>()
    }
    /// Sets the raw value of `ch19`.
    #[inline(always)]
    pub fn set_ch19_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[27..28].store_le(value);
    }
    /// Sets the value of `ch19`.
    #[inline(always)]
    pub fn set_ch19(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[27..28].store_le(value);
        Ok(())
    }
    /// Returns the value of `ch20`.
    ///
    /// Состояние_канала_CH20
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn ch20(&self) -> bool {
        self.ch20_raw_val() == 1
    }
    /// Returns the raw value of `ch20`.
    ///
    /// - Start bit: 28
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch20_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[28..29].load_le::<u8>()
    }
    /// Sets the raw value of `ch20`.
    #[inline(always)]
    pub fn set_ch20_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[28..29].store_le(value);
    }
    /// Sets the value of `ch20`.
    #[inline(always)]
    pub fn set_ch20(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[28..29].store_le(value);
        Ok(())
    }
    /// Returns the value of `ch21`.
    ///
    /// Состояние_канала_CH21
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn ch21(&self) -> bool {
        self.ch21_raw_val() == 1
    }
    /// Returns the raw value of `ch21`.
    ///
    /// - Start bit: 29
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch21_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[29..30].load_le::<u8>()
    }
    /// Sets the raw value of `ch21`.
    #[inline(always)]
    pub fn set_ch21_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[29..30].store_le(value);
    }
    /// Sets the value of `ch21`.
    #[inline(always)]
    pub fn set_ch21(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[29..30].store_le(value);
        Ok(())
    }
    /// Returns the value of `ch22`.
    ///
    /// Состояние_канала_CH22
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn ch22(&self) -> bool {
        self.ch22_raw_val() == 1
    }
    /// Returns the raw value of `ch22`.
    ///
    /// - Start bit: 30
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch22_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[30..31].load_le::<u8>()
    }
    /// Sets the raw value of `ch22`.
    #[inline(always)]
    pub fn set_ch22_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[30..31].store_le(value);
    }
    /// Sets the value of `ch22`.
    #[inline(always)]
    pub fn set_ch22(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[30..31].store_le(value);
        Ok(())
    }
    /// Returns the value of `ch23`.
    ///
    /// Состояние_канала_CH23
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn ch23(&self) -> bool {
        self.ch23_raw_val() == 1
    }
    /// Returns the raw value of `ch23`.
    ///
    /// - Start bit: 31
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch23_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[31..32].load_le::<u8>()
    }
    /// Sets the raw value of `ch23`.
    #[inline(always)]
    pub fn set_ch23_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[31..32].store_le(value);
    }
    /// Sets the value of `ch23`.
    #[inline(always)]
    pub fn set_ch23(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[31..32].store_le(value);
        Ok(())
    }
    /// Returns the value of `ch24`.
    ///
    /// Состояние_канала_CH24
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn ch24(&self) -> bool {
        self.ch24_raw_val() == 1
    }
    /// Returns the raw value of `ch24`.
    ///
    /// - Start bit: 32
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch24_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[32..33].load_le::<u8>()
    }
    /// Sets the raw value of `ch24`.
    #[inline(always)]
    pub fn set_ch24_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[32..33].store_le(value);
    }
    /// Sets the value of `ch24`.
    #[inline(always)]
    pub fn set_ch24(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[32..33].store_le(value);
        Ok(())
    }
    /// Returns the value of `ch25`.
    ///
    /// Состояние_канала_CH25
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn ch25(&self) -> bool {
        self.ch25_raw_val() == 1
    }
    /// Returns the raw value of `ch25`.
    ///
    /// - Start bit: 33
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch25_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[33..34].load_le::<u8>()
    }
    /// Sets the raw value of `ch25`.
    #[inline(always)]
    pub fn set_ch25_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[33..34].store_le(value);
    }
    /// Sets the value of `ch25`.
    #[inline(always)]
    pub fn set_ch25(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[33..34].store_le(value);
        Ok(())
    }
    /// Returns the value of `ch26`.
    ///
    /// Состояние_канала_CH26
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn ch26(&self) -> bool {
        self.ch26_raw_val() == 1
    }
    /// Returns the raw value of `ch26`.
    ///
    /// - Start bit: 34
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch26_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[34..35].load_le::<u8>()
    }
    /// Sets the raw value of `ch26`.
    #[inline(always)]
    pub fn set_ch26_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[34..35].store_le(value);
    }
    /// Sets the value of `ch26`.
    #[inline(always)]
    pub fn set_ch26(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[34..35].store_le(value);
        Ok(())
    }
    /// Returns the value of `ch27`.
    ///
    /// Состояние_канала_CH27
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn ch27(&self) -> bool {
        self.ch27_raw_val() == 1
    }
    /// Returns the raw value of `ch27`.
    ///
    /// - Start bit: 35
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch27_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[35..36].load_le::<u8>()
    }
    /// Sets the raw value of `ch27`.
    #[inline(always)]
    pub fn set_ch27_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[35..36].store_le(value);
    }
    /// Sets the value of `ch27`.
    #[inline(always)]
    pub fn set_ch27(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[35..36].store_le(value);
        Ok(())
    }
    /// Returns the value of `ch28`.
    ///
    /// Состояние_канала_CH28
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn ch28(&self) -> bool {
        self.ch28_raw_val() == 1
    }
    /// Returns the raw value of `ch28`.
    ///
    /// - Start bit: 36
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch28_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[36..37].load_le::<u8>()
    }
    /// Sets the raw value of `ch28`.
    #[inline(always)]
    pub fn set_ch28_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[36..37].store_le(value);
    }
    /// Sets the value of `ch28`.
    #[inline(always)]
    pub fn set_ch28(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[36..37].store_le(value);
        Ok(())
    }
    /// Returns the value of `ch29`.
    ///
    /// Состояние_канала_CH29
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn ch29(&self) -> bool {
        self.ch29_raw_val() == 1
    }
    /// Returns the raw value of `ch29`.
    ///
    /// - Start bit: 37
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch29_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[37..38].load_le::<u8>()
    }
    /// Sets the raw value of `ch29`.
    #[inline(always)]
    pub fn set_ch29_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[37..38].store_le(value);
    }
    /// Sets the value of `ch29`.
    #[inline(always)]
    pub fn set_ch29(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[37..38].store_le(value);
        Ok(())
    }
    /// Returns the value of `ch30`.
    ///
    /// Состояние_канала_CH30
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn ch30(&self) -> bool {
        self.ch30_raw_val() == 1
    }
    /// Returns the raw value of `ch30`.
    ///
    /// - Start bit: 38
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch30_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[38..39].load_le::<u8>()
    }
    /// Sets the raw value of `ch30`.
    #[inline(always)]
    pub fn set_ch30_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[38..39].store_le(value);
    }
    /// Sets the value of `ch30`.
    #[inline(always)]
    pub fn set_ch30(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[38..39].store_le(value);
        Ok(())
    }
    /// Returns the value of `ch31`.
    ///
    /// Состояние_канала_CH31
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn ch31(&self) -> bool {
        self.ch31_raw_val() == 1
    }
    /// Returns the raw value of `ch31`.
    ///
    /// - Start bit: 39
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch31_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[39..40].load_le::<u8>()
    }
    /// Sets the raw value of `ch31`.
    #[inline(always)]
    pub fn set_ch31_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[39..40].store_le(value);
    }
    /// Sets the value of `ch31`.
    #[inline(always)]
    pub fn set_ch31(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[39..40].store_le(value);
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for EkIoDiStatus {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 5 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 5];
        raw.copy_from_slice(&payload[..5]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for EkIoDiStatus {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        unimplemented!()
    }
    fn is_extended(&self) -> bool {
        match self.id() {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for EkIoDiStatus {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("EkIoDiStatus")
                .field("module_address", &self.module_address())
                .field("ch00", &self.ch00())
                .field("ch01", &self.ch01())
                .field("ch02", &self.ch02())
                .field("ch03", &self.ch03())
                .field("ch04", &self.ch04())
                .field("ch05", &self.ch05())
                .field("ch06", &self.ch06())
                .field("ch07", &self.ch07())
                .field("ch08", &self.ch08())
                .field("ch09", &self.ch09())
                .field("ch10", &self.ch10())
                .field("ch11", &self.ch11())
                .field("ch12", &self.ch12())
                .field("ch13", &self.ch13())
                .field("ch14", &self.ch14())
                .field("ch15", &self.ch15())
                .field("ch16", &self.ch16())
                .field("ch17", &self.ch17())
                .field("ch18", &self.ch18())
                .field("ch19", &self.ch19())
                .field("ch20", &self.ch20())
                .field("ch21", &self.ch21())
                .field("ch22", &self.ch22())
                .field("ch23", &self.ch23())
                .field("ch24", &self.ch24())
                .field("ch25", &self.ch25())
                .field("ch26", &self.ch26())
                .field("ch27", &self.ch27())
                .field("ch28", &self.ch28())
                .field("ch29", &self.ch29())
                .field("ch30", &self.ch30())
                .field("ch31", &self.ch31())
                .finish()
        } else {
            f.debug_tuple("EkIoDiStatus").field(&self.raw).finish()
        }
    }
}
/// EK_IO_RQ_control
///
/// - Standard ID: 81 (0x51)
/// - Size: 2 bytes
#[derive(Clone, Copy)]
pub struct EkIoRqControl {
    raw: [u8; 2],
}
#[allow(
    clippy::absurd_extreme_comparisons,
    clippy::excessive_precision,
    clippy::manual_range_contains,
    clippy::unnecessary_cast,
    clippy::useless_conversion,
    unused_comparisons,
    unused_variables,
)]
#[allow(dead_code)]
impl EkIoRqControl {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x51).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 2;
    pub const MODULE_ADDRESS_MIN: u8 = 0_u8;
    pub const MODULE_ADDRESS_MAX: u8 = 15_u8;
    /// Constructs a new `EK_IO_RQ_control` message from values.
    pub fn new(
        module_address: u8,
        ch0: bool,
        ch1: bool,
        ch2: bool,
        ch3: bool,
        ch4: bool,
        ch5: bool,
        ch6: bool,
        ch7: bool,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 2] };
        res.set_module_address(module_address)?;
        res.set_ch0(ch0)?;
        res.set_ch1(ch1)?;
        res.set_ch2(ch2)?;
        res.set_ch3(ch3)?;
        res.set_ch4(ch4)?;
        res.set_ch5(ch5)?;
        res.set_ch6(ch6)?;
        res.set_ch7(ch7)?;
        Ok(res)
    }
    /// Returns the raw `EK_IO_RQ_control` message payload.
    pub fn raw(&self) -> &[u8; 2] {
        &self.raw
    }
    /// Returns the value of `module_address`.
    ///
    /// Адрес_модуля
    ///
    /// - Min: 0
    /// - Max: 15
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_address(&self) -> u8 {
        self.module_address_raw_val()
    }
    /// Returns the raw value of `module_address`.
    ///
    /// - Start bit: 0
    /// - Signal size: 4 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_address_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[0..4].load_le::<u8>()
    }
    /// Sets the raw value of `module_address`.
    #[inline(always)]
    pub fn set_module_address_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[0..4].store_le(value);
    }
    /// Sets the value of `module_address`.
    #[inline(always)]
    pub fn set_module_address(&mut self, value: u8) -> Result<(), CanError> {
        if value < 0_u8 || 15_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: EkIoRqControl::MESSAGE_ID,
            });
        }
        self.raw.view_bits_mut::<Lsb0>()[0..4].store_le(value);
        Ok(())
    }
    /// Returns the value of `ch0`.
    ///
    /// Состояние_реле_CH0
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn ch0(&self) -> bool {
        self.ch0_raw_val() == 1
    }
    /// Returns the raw value of `ch0`.
    ///
    /// - Start bit: 8
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch0_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[8..9].load_le::<u8>()
    }
    /// Sets the raw value of `ch0`.
    #[inline(always)]
    pub fn set_ch0_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[8..9].store_le(value);
    }
    /// Sets the value of `ch0`.
    #[inline(always)]
    pub fn set_ch0(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[8..9].store_le(value);
        Ok(())
    }
    /// Returns the value of `ch1`.
    ///
    /// Состояние_реле_CH1
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn ch1(&self) -> bool {
        self.ch1_raw_val() == 1
    }
    /// Returns the raw value of `ch1`.
    ///
    /// - Start bit: 9
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch1_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[9..10].load_le::<u8>()
    }
    /// Sets the raw value of `ch1`.
    #[inline(always)]
    pub fn set_ch1_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[9..10].store_le(value);
    }
    /// Sets the value of `ch1`.
    #[inline(always)]
    pub fn set_ch1(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[9..10].store_le(value);
        Ok(())
    }
    /// Returns the value of `ch2`.
    ///
    /// Состояние_реле_CH2
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn ch2(&self) -> bool {
        self.ch2_raw_val() == 1
    }
    /// Returns the raw value of `ch2`.
    ///
    /// - Start bit: 10
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch2_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[10..11].load_le::<u8>()
    }
    /// Sets the raw value of `ch2`.
    #[inline(always)]
    pub fn set_ch2_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[10..11].store_le(value);
    }
    /// Sets the value of `ch2`.
    #[inline(always)]
    pub fn set_ch2(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[10..11].store_le(value);
        Ok(())
    }
    /// Returns the value of `ch3`.
    ///
    /// Состояние_реле_CH3
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn ch3(&self) -> bool {
        self.ch3_raw_val() == 1
    }
    /// Returns the raw value of `ch3`.
    ///
    /// - Start bit: 11
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch3_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[11..12].load_le::<u8>()
    }
    /// Sets the raw value of `ch3`.
    #[inline(always)]
    pub fn set_ch3_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[11..12].store_le(value);
    }
    /// Sets the value of `ch3`.
    #[inline(always)]
    pub fn set_ch3(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[11..12].store_le(value);
        Ok(())
    }
    /// Returns the value of `ch4`.
    ///
    /// Состояние_реле_CH4
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn ch4(&self) -> bool {
        self.ch4_raw_val() == 1
    }
    /// Returns the raw value of `ch4`.
    ///
    /// - Start bit: 12
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch4_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[12..13].load_le::<u8>()
    }
    /// Sets the raw value of `ch4`.
    #[inline(always)]
    pub fn set_ch4_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[12..13].store_le(value);
    }
    /// Sets the value of `ch4`.
    #[inline(always)]
    pub fn set_ch4(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[12..13].store_le(value);
        Ok(())
    }
    /// Returns the value of `ch5`.
    ///
    /// Состояние_реле_CH5
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn ch5(&self) -> bool {
        self.ch5_raw_val() == 1
    }
    /// Returns the raw value of `ch5`.
    ///
    /// - Start bit: 13
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch5_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[13..14].load_le::<u8>()
    }
    /// Sets the raw value of `ch5`.
    #[inline(always)]
    pub fn set_ch5_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[13..14].store_le(value);
    }
    /// Sets the value of `ch5`.
    #[inline(always)]
    pub fn set_ch5(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[13..14].store_le(value);
        Ok(())
    }
    /// Returns the value of `ch6`.
    ///
    /// Состояние_реле_CH6
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn ch6(&self) -> bool {
        self.ch6_raw_val() == 1
    }
    /// Returns the raw value of `ch6`.
    ///
    /// - Start bit: 14
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch6_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[14..15].load_le::<u8>()
    }
    /// Sets the raw value of `ch6`.
    #[inline(always)]
    pub fn set_ch6_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[14..15].store_le(value);
    }
    /// Sets the value of `ch6`.
    #[inline(always)]
    pub fn set_ch6(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[14..15].store_le(value);
        Ok(())
    }
    /// Returns the value of `ch7`.
    ///
    /// Состояние_реле_CH7
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn ch7(&self) -> bool {
        self.ch7_raw_val() == 1
    }
    /// Returns the raw value of `ch7`.
    ///
    /// - Start bit: 15
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn ch7_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[15..16].load_le::<u8>()
    }
    /// Sets the raw value of `ch7`.
    #[inline(always)]
    pub fn set_ch7_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[15..16].store_le(value);
    }
    /// Sets the value of `ch7`.
    #[inline(always)]
    pub fn set_ch7(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw.view_bits_mut::<Lsb0>()[15..16].store_le(value);
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for EkIoRqControl {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 2 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 2];
        raw.copy_from_slice(&payload[..2]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for EkIoRqControl {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        unimplemented!()
    }
    fn is_extended(&self) -> bool {
        match self.id() {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for EkIoRqControl {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("EkIoRqControl")
                .field("module_address", &self.module_address())
                .field("ch0", &self.ch0())
                .field("ch1", &self.ch1())
                .field("ch2", &self.ch2())
                .field("ch3", &self.ch3())
                .field("ch4", &self.ch4())
                .field("ch5", &self.ch5())
                .field("ch6", &self.ch6())
                .field("ch7", &self.ch7())
                .finish()
        } else {
            f.debug_tuple("EkIoRqControl").field(&self.raw).finish()
        }
    }
}
/// EK_IO_AIR_channel_status
///
/// - Standard ID: 47 (0x2f)
/// - Size: 8 bytes
///
/// Показания отдельного канала
#[derive(Clone, Copy)]
pub struct EkIoAirChannelStatus {
    raw: [u8; 8],
}
#[allow(
    clippy::absurd_extreme_comparisons,
    clippy::excessive_precision,
    clippy::manual_range_contains,
    clippy::unnecessary_cast,
    clippy::useless_conversion,
    unused_comparisons,
    unused_variables,
)]
#[allow(dead_code)]
impl EkIoAirChannelStatus {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x2f).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 8;
    pub const MODULE_ADDRESS_MIN: u8 = 0_u8;
    pub const MODULE_ADDRESS_MAX: u8 = 15_u8;
    pub const CHANNEL_NUMBER_MIN: u8 = 0_u8;
    pub const CHANNEL_NUMBER_MAX: u8 = 15_u8;
    pub const TEMPERATURE_MIN: i32 = -300_i32;
    pub const TEMPERATURE_MAX: i32 = 1000_i32;
    pub const RESISTANCE_MIN: f32 = 0_f32;
    pub const RESISTANCE_MAX: f32 = 1_f32;
    /// Constructs a new `EK_IO_AIR_channel_status` message from values.
    pub fn new(
        module_address: u8,
        channel_number: u8,
        temperature: i32,
        resistance: f32,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 8] };
        res.set_module_address(module_address)?;
        res.set_channel_number(channel_number)?;
        res.set_temperature(temperature)?;
        res.set_resistance(resistance)?;
        Ok(res)
    }
    /// Returns the raw `EK_IO_AIR_channel_status` message payload.
    pub fn raw(&self) -> &[u8; 8] {
        &self.raw
    }
    /// Returns the value of `module_address`.
    ///
    /// Адрес_модуля
    ///
    /// - Min: 0
    /// - Max: 15
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_address(&self) -> u8 {
        self.module_address_raw_val()
    }
    /// Returns the raw value of `module_address`.
    ///
    /// - Start bit: 0
    /// - Signal size: 4 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_address_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[0..4].load_le::<u8>()
    }
    /// Sets the raw value of `module_address`.
    #[inline(always)]
    pub fn set_module_address_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[0..4].store_le(value);
    }
    /// Sets the value of `module_address`.
    #[inline(always)]
    pub fn set_module_address(&mut self, value: u8) -> Result<(), CanError> {
        if value < 0_u8 || 15_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: EkIoAirChannelStatus::MESSAGE_ID,
            });
        }
        self.raw.view_bits_mut::<Lsb0>()[0..4].store_le(value);
        Ok(())
    }
    /// Returns the value of `channel_number`.
    ///
    /// Номер_канала
    ///
    /// - Min: 0
    /// - Max: 15
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn channel_number(&self) -> u8 {
        self.channel_number_raw_val()
    }
    /// Returns the raw value of `channel_number`.
    ///
    /// - Start bit: 4
    /// - Signal size: 4 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn channel_number_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[4..8].load_le::<u8>()
    }
    /// Sets the raw value of `channel_number`.
    #[inline(always)]
    pub fn set_channel_number_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[4..8].store_le(value);
    }
    /// Sets the value of `channel_number`.
    #[inline(always)]
    pub fn set_channel_number(&mut self, value: u8) -> Result<(), CanError> {
        if value < 0_u8 || 15_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: EkIoAirChannelStatus::MESSAGE_ID,
            });
        }
        self.raw.view_bits_mut::<Lsb0>()[4..8].store_le(value);
        Ok(())
    }
    /// Returns the value of `temperature`.
    ///
    /// Температура
    ///
    /// - Min: -300
    /// - Max: 1000
    /// - Unit: "℃"
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: -300
    #[inline(always)]
    pub fn temperature(&self) -> i32 {
        let signal = self.raw.view_bits::<Lsb0>()[8..25].load_le::<u32>();
        let factor = 1;
        let signal = signal as i32;
        i32::from(signal).saturating_mul(factor).saturating_sub(300)
    }
    /// Returns the raw value of `temperature`.
    ///
    /// - Start bit: 8
    /// - Signal size: 17 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn temperature_raw_val(&self) -> u32 {
        self.raw.view_bits::<Lsb0>()[8..25].load_le::<u32>()
    }
    /// Sets the raw value of `temperature`.
    #[inline(always)]
    pub fn set_temperature_raw_val(&mut self, value: u32) {
        self.raw.view_bits_mut::<Lsb0>()[8..25].store_le(value);
    }
    /// Sets the value of `temperature`.
    #[inline(always)]
    pub fn set_temperature(&mut self, value: i32) -> Result<(), CanError> {
        if value < -300_i32 || 1000_i32 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: EkIoAirChannelStatus::MESSAGE_ID,
            });
        }
        let factor = 1;
        let value = value
            .checked_add(300)
            .ok_or(CanError::ParameterOutOfRange {
                message_id: EkIoAirChannelStatus::MESSAGE_ID,
            })?;
        let value = (value / factor) as u32;
        self.raw.view_bits_mut::<Lsb0>()[8..25].store_le(value);
        Ok(())
    }
    /// Returns the value of `resistance`.
    ///
    /// Сопротивление_как_доля_сопротивления_опорного_резистора
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 0.000001
    /// - Offset: 0
    #[inline(always)]
    pub fn resistance(&self) -> f32 {
        let signal = self.raw.view_bits::<Lsb0>()[25..45].load_le::<u32>();
        let factor = 0.000001_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }
    /// Returns the raw value of `resistance`.
    ///
    /// - Start bit: 25
    /// - Signal size: 20 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn resistance_raw_val(&self) -> u32 {
        self.raw.view_bits::<Lsb0>()[25..45].load_le::<u32>()
    }
    /// Sets the raw value of `resistance`.
    #[inline(always)]
    pub fn set_resistance_raw_val(&mut self, value: u32) {
        self.raw.view_bits_mut::<Lsb0>()[25..45].store_le(value);
    }
    /// Sets the value of `resistance`.
    #[inline(always)]
    pub fn set_resistance(&mut self, value: f32) -> Result<(), CanError> {
        if value < 0_f32 || 1_f32 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: EkIoAirChannelStatus::MESSAGE_ID,
            });
        }
        let factor = 0.000001_f32;
        let offset = 0_f32;
        let value = ((value - offset) / factor) as u32;
        self.raw.view_bits_mut::<Lsb0>()[25..45].store_le(value);
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for EkIoAirChannelStatus {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 8 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 8];
        raw.copy_from_slice(&payload[..8]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for EkIoAirChannelStatus {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        unimplemented!()
    }
    fn is_extended(&self) -> bool {
        match self.id() {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for EkIoAirChannelStatus {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("EkIoAirChannelStatus")
                .field("module_address", &self.module_address())
                .field("channel_number", &self.channel_number())
                .field("temperature", &self.temperature())
                .field("resistance", &self.resistance())
                .finish()
        } else {
            f.debug_tuple("EkIoAirChannelStatus").field(&self.raw).finish()
        }
    }
}
/// EK_IO_AIPDC_module_status
///
/// - Standard ID: 44 (0x2c)
/// - Size: 8 bytes
///
/// Статус модуля
#[derive(Clone, Copy)]
pub struct EkIoAipdcModuleStatus {
    raw: [u8; 8],
}
#[allow(
    clippy::absurd_extreme_comparisons,
    clippy::excessive_precision,
    clippy::manual_range_contains,
    clippy::unnecessary_cast,
    clippy::useless_conversion,
    unused_comparisons,
    unused_variables,
)]
#[allow(dead_code)]
impl EkIoAipdcModuleStatus {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x2c).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 8;
    pub const MODULE_ADDRESS_MIN: u8 = 0_u8;
    pub const MODULE_ADDRESS_MAX: u8 = 15_u8;
    /// Constructs a new `EK_IO_AIPDC_module_status` message from values.
    pub fn new(module_address: u8) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 8] };
        res.set_module_address(module_address)?;
        Ok(res)
    }
    /// Returns the raw `EK_IO_AIPDC_module_status` message payload.
    pub fn raw(&self) -> &[u8; 8] {
        &self.raw
    }
    /// Returns the value of `module_address`.
    ///
    /// Адрес_модуля
    ///
    /// - Min: 0
    /// - Max: 15
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_address(&self) -> u8 {
        self.module_address_raw_val()
    }
    /// Returns the raw value of `module_address`.
    ///
    /// - Start bit: 0
    /// - Signal size: 4 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_address_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[0..4].load_le::<u8>()
    }
    /// Sets the raw value of `module_address`.
    #[inline(always)]
    pub fn set_module_address_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[0..4].store_le(value);
    }
    /// Sets the value of `module_address`.
    #[inline(always)]
    pub fn set_module_address(&mut self, value: u8) -> Result<(), CanError> {
        if value < 0_u8 || 15_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: EkIoAipdcModuleStatus::MESSAGE_ID,
            });
        }
        self.raw.view_bits_mut::<Lsb0>()[0..4].store_le(value);
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for EkIoAipdcModuleStatus {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 8 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 8];
        raw.copy_from_slice(&payload[..8]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for EkIoAipdcModuleStatus {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        unimplemented!()
    }
    fn is_extended(&self) -> bool {
        match self.id() {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for EkIoAipdcModuleStatus {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("EkIoAipdcModuleStatus")
                .field("module_address", &self.module_address())
                .finish()
        } else {
            f.debug_tuple("EkIoAipdcModuleStatus").field(&self.raw).finish()
        }
    }
}
/// EK_IO_AIPDC_channel_status_1
///
/// - Standard ID: 45 (0x2d)
/// - Size: 8 bytes
///
/// Показания отдельного канала (1)
#[derive(Clone, Copy)]
pub struct EkIoAipdcChannelStatus1 {
    raw: [u8; 8],
}
#[allow(
    clippy::absurd_extreme_comparisons,
    clippy::excessive_precision,
    clippy::manual_range_contains,
    clippy::unnecessary_cast,
    clippy::useless_conversion,
    unused_comparisons,
    unused_variables,
)]
#[allow(dead_code)]
impl EkIoAipdcChannelStatus1 {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x2d).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 8;
    pub const MODULE_ADDRESS_MIN: u8 = 0_u8;
    pub const MODULE_ADDRESS_MAX: u8 = 15_u8;
    pub const CHANNEL_NUMBER_MIN: u8 = 0_u8;
    pub const CHANNEL_NUMBER_MAX: u8 = 15_u8;
    pub const SHUNT_VOLTAGE_MIN: f32 = -82_f32;
    pub const SHUNT_VOLTAGE_MAX: f32 = 82_f32;
    pub const BUS_VOLTAGE_MIN: f32 = 0_f32;
    pub const BUS_VOLTAGE_MAX: f32 = 42_f32;
    /// Constructs a new `EK_IO_AIPDC_channel_status_1` message from values.
    pub fn new(
        module_address: u8,
        channel_number: u8,
        shunt_voltage: f32,
        bus_voltage: f32,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 8] };
        res.set_module_address(module_address)?;
        res.set_channel_number(channel_number)?;
        res.set_shunt_voltage(shunt_voltage)?;
        res.set_bus_voltage(bus_voltage)?;
        Ok(res)
    }
    /// Returns the raw `EK_IO_AIPDC_channel_status_1` message payload.
    pub fn raw(&self) -> &[u8; 8] {
        &self.raw
    }
    /// Returns the value of `module_address`.
    ///
    /// Адрес_модуля
    ///
    /// - Min: 0
    /// - Max: 15
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_address(&self) -> u8 {
        self.module_address_raw_val()
    }
    /// Returns the raw value of `module_address`.
    ///
    /// - Start bit: 0
    /// - Signal size: 4 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_address_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[0..4].load_le::<u8>()
    }
    /// Sets the raw value of `module_address`.
    #[inline(always)]
    pub fn set_module_address_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[0..4].store_le(value);
    }
    /// Sets the value of `module_address`.
    #[inline(always)]
    pub fn set_module_address(&mut self, value: u8) -> Result<(), CanError> {
        if value < 0_u8 || 15_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: EkIoAipdcChannelStatus1::MESSAGE_ID,
            });
        }
        self.raw.view_bits_mut::<Lsb0>()[0..4].store_le(value);
        Ok(())
    }
    /// Returns the value of `channel_number`.
    ///
    /// Номер_канала
    ///
    /// - Min: 0
    /// - Max: 15
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn channel_number(&self) -> u8 {
        self.channel_number_raw_val()
    }
    /// Returns the raw value of `channel_number`.
    ///
    /// - Start bit: 4
    /// - Signal size: 4 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn channel_number_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[4..8].load_le::<u8>()
    }
    /// Sets the raw value of `channel_number`.
    #[inline(always)]
    pub fn set_channel_number_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[4..8].store_le(value);
    }
    /// Sets the value of `channel_number`.
    #[inline(always)]
    pub fn set_channel_number(&mut self, value: u8) -> Result<(), CanError> {
        if value < 0_u8 || 15_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: EkIoAipdcChannelStatus1::MESSAGE_ID,
            });
        }
        self.raw.view_bits_mut::<Lsb0>()[4..8].store_le(value);
        Ok(())
    }
    /// Returns the value of `shunt_voltage`.
    ///
    /// Падение_напряжения_на_шунте
    ///
    /// - Min: -82
    /// - Max: 82
    /// - Unit: "мВ"
    /// - Receivers: Vector__XXX
    /// - Factor: 0.0001
    /// - Offset: -82
    #[inline(always)]
    pub fn shunt_voltage(&self) -> f32 {
        let signal = self.raw.view_bits::<Lsb0>()[8..29].load_le::<u32>();
        let factor = 0.0001_f32;
        let offset = -82_f32;
        (signal as f32) * factor + offset
    }
    /// Returns the raw value of `shunt_voltage`.
    ///
    /// - Start bit: 8
    /// - Signal size: 21 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn shunt_voltage_raw_val(&self) -> u32 {
        self.raw.view_bits::<Lsb0>()[8..29].load_le::<u32>()
    }
    /// Sets the raw value of `shunt_voltage`.
    #[inline(always)]
    pub fn set_shunt_voltage_raw_val(&mut self, value: u32) {
        self.raw.view_bits_mut::<Lsb0>()[8..29].store_le(value);
    }
    /// Sets the value of `shunt_voltage`.
    #[inline(always)]
    pub fn set_shunt_voltage(&mut self, value: f32) -> Result<(), CanError> {
        if value < -82_f32 || 82_f32 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: EkIoAipdcChannelStatus1::MESSAGE_ID,
            });
        }
        let factor = 0.0001_f32;
        let offset = -82_f32;
        let value = ((value - offset) / factor) as u32;
        self.raw.view_bits_mut::<Lsb0>()[8..29].store_le(value);
        Ok(())
    }
    /// Returns the value of `bus_voltage`.
    ///
    /// Напряжение
    ///
    /// - Min: 0
    /// - Max: 42
    /// - Unit: "В"
    /// - Receivers: Vector__XXX
    /// - Factor: 0.00001
    /// - Offset: 0
    #[inline(always)]
    pub fn bus_voltage(&self) -> f32 {
        let signal = self.raw.view_bits::<Lsb0>()[29..52].load_le::<u32>();
        let factor = 0.00001_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }
    /// Returns the raw value of `bus_voltage`.
    ///
    /// - Start bit: 29
    /// - Signal size: 23 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn bus_voltage_raw_val(&self) -> u32 {
        self.raw.view_bits::<Lsb0>()[29..52].load_le::<u32>()
    }
    /// Sets the raw value of `bus_voltage`.
    #[inline(always)]
    pub fn set_bus_voltage_raw_val(&mut self, value: u32) {
        self.raw.view_bits_mut::<Lsb0>()[29..52].store_le(value);
    }
    /// Sets the value of `bus_voltage`.
    #[inline(always)]
    pub fn set_bus_voltage(&mut self, value: f32) -> Result<(), CanError> {
        if value < 0_f32 || 42_f32 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: EkIoAipdcChannelStatus1::MESSAGE_ID,
            });
        }
        let factor = 0.00001_f32;
        let offset = 0_f32;
        let value = ((value - offset) / factor) as u32;
        self.raw.view_bits_mut::<Lsb0>()[29..52].store_le(value);
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for EkIoAipdcChannelStatus1 {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 8 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 8];
        raw.copy_from_slice(&payload[..8]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for EkIoAipdcChannelStatus1 {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        unimplemented!()
    }
    fn is_extended(&self) -> bool {
        match self.id() {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for EkIoAipdcChannelStatus1 {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("EkIoAipdcChannelStatus1")
                .field("module_address", &self.module_address())
                .field("channel_number", &self.channel_number())
                .field("shunt_voltage", &self.shunt_voltage())
                .field("bus_voltage", &self.bus_voltage())
                .finish()
        } else {
            f.debug_tuple("EkIoAipdcChannelStatus1").field(&self.raw).finish()
        }
    }
}
/// EK_IO_AIPDC_channel_status_2
///
/// - Standard ID: 46 (0x2e)
/// - Size: 8 bytes
///
/// Показания отдельного канала (2)
#[derive(Clone, Copy)]
pub struct EkIoAipdcChannelStatus2 {
    raw: [u8; 8],
}
#[allow(
    clippy::absurd_extreme_comparisons,
    clippy::excessive_precision,
    clippy::manual_range_contains,
    clippy::unnecessary_cast,
    clippy::useless_conversion,
    unused_comparisons,
    unused_variables,
)]
#[allow(dead_code)]
impl EkIoAipdcChannelStatus2 {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x2e).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 8;
    pub const MODULE_ADDRESS_MIN: u8 = 0_u8;
    pub const MODULE_ADDRESS_MAX: u8 = 15_u8;
    pub const CHANNEL_NUMBER_MIN: u8 = 0_u8;
    pub const CHANNEL_NUMBER_MAX: u8 = 15_u8;
    pub const CURRENT_MIN: f32 = 0_f32;
    pub const CURRENT_MAX: f32 = 10_f32;
    pub const POWER_MIN: f32 = 0_f32;
    pub const POWER_MAX: f32 = 360_f32;
    /// Constructs a new `EK_IO_AIPDC_channel_status_2` message from values.
    pub fn new(
        module_address: u8,
        channel_number: u8,
        current: f32,
        power: f32,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 8] };
        res.set_module_address(module_address)?;
        res.set_channel_number(channel_number)?;
        res.set_current(current)?;
        res.set_power(power)?;
        Ok(res)
    }
    /// Returns the raw `EK_IO_AIPDC_channel_status_2` message payload.
    pub fn raw(&self) -> &[u8; 8] {
        &self.raw
    }
    /// Returns the value of `module_address`.
    ///
    /// Адрес_модуля
    ///
    /// - Min: 0
    /// - Max: 15
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_address(&self) -> u8 {
        self.module_address_raw_val()
    }
    /// Returns the raw value of `module_address`.
    ///
    /// - Start bit: 0
    /// - Signal size: 4 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_address_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[0..4].load_le::<u8>()
    }
    /// Sets the raw value of `module_address`.
    #[inline(always)]
    pub fn set_module_address_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[0..4].store_le(value);
    }
    /// Sets the value of `module_address`.
    #[inline(always)]
    pub fn set_module_address(&mut self, value: u8) -> Result<(), CanError> {
        if value < 0_u8 || 15_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: EkIoAipdcChannelStatus2::MESSAGE_ID,
            });
        }
        self.raw.view_bits_mut::<Lsb0>()[0..4].store_le(value);
        Ok(())
    }
    /// Returns the value of `channel_number`.
    ///
    /// Номер_канала
    ///
    /// - Min: 0
    /// - Max: 15
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn channel_number(&self) -> u8 {
        self.channel_number_raw_val()
    }
    /// Returns the raw value of `channel_number`.
    ///
    /// - Start bit: 4
    /// - Signal size: 4 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn channel_number_raw_val(&self) -> u8 {
        self.raw.view_bits::<Lsb0>()[4..8].load_le::<u8>()
    }
    /// Sets the raw value of `channel_number`.
    #[inline(always)]
    pub fn set_channel_number_raw_val(&mut self, value: u8) {
        self.raw.view_bits_mut::<Lsb0>()[4..8].store_le(value);
    }
    /// Sets the value of `channel_number`.
    #[inline(always)]
    pub fn set_channel_number(&mut self, value: u8) -> Result<(), CanError> {
        if value < 0_u8 || 15_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: EkIoAipdcChannelStatus2::MESSAGE_ID,
            });
        }
        self.raw.view_bits_mut::<Lsb0>()[4..8].store_le(value);
        Ok(())
    }
    /// Returns the value of `current`.
    ///
    /// Ток
    ///
    /// - Min: 0
    /// - Max: 10
    /// - Unit: "А"
    /// - Receivers: Vector__XXX
    /// - Factor: 0.000001
    /// - Offset: 0
    #[inline(always)]
    pub fn current(&self) -> f32 {
        let signal = self.raw.view_bits::<Lsb0>()[8..32].load_le::<u32>();
        let factor = 0.000001_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }
    /// Returns the raw value of `current`.
    ///
    /// - Start bit: 8
    /// - Signal size: 24 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn current_raw_val(&self) -> u32 {
        self.raw.view_bits::<Lsb0>()[8..32].load_le::<u32>()
    }
    /// Sets the raw value of `current`.
    #[inline(always)]
    pub fn set_current_raw_val(&mut self, value: u32) {
        self.raw.view_bits_mut::<Lsb0>()[8..32].store_le(value);
    }
    /// Sets the value of `current`.
    #[inline(always)]
    pub fn set_current(&mut self, value: f32) -> Result<(), CanError> {
        if value < 0_f32 || 10_f32 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: EkIoAipdcChannelStatus2::MESSAGE_ID,
            });
        }
        let factor = 0.000001_f32;
        let offset = 0_f32;
        let value = ((value - offset) / factor) as u32;
        self.raw.view_bits_mut::<Lsb0>()[8..32].store_le(value);
        Ok(())
    }
    /// Returns the value of `power`.
    ///
    /// Мощность
    ///
    /// - Min: 0
    /// - Max: 360
    /// - Unit: "Вт"
    /// - Receivers: Vector__XXX
    /// - Factor: 0.000001
    /// - Offset: 0
    #[inline(always)]
    pub fn power(&self) -> f32 {
        let signal = self.raw.view_bits::<Lsb0>()[32..61].load_le::<u32>();
        let factor = 0.000001_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }
    /// Returns the raw value of `power`.
    ///
    /// - Start bit: 32
    /// - Signal size: 29 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn power_raw_val(&self) -> u32 {
        self.raw.view_bits::<Lsb0>()[32..61].load_le::<u32>()
    }
    /// Sets the raw value of `power`.
    #[inline(always)]
    pub fn set_power_raw_val(&mut self, value: u32) {
        self.raw.view_bits_mut::<Lsb0>()[32..61].store_le(value);
    }
    /// Sets the value of `power`.
    #[inline(always)]
    pub fn set_power(&mut self, value: f32) -> Result<(), CanError> {
        if value < 0_f32 || 360_f32 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: EkIoAipdcChannelStatus2::MESSAGE_ID,
            });
        }
        let factor = 0.000001_f32;
        let offset = 0_f32;
        let value = ((value - offset) / factor) as u32;
        self.raw.view_bits_mut::<Lsb0>()[32..61].store_le(value);
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for EkIoAipdcChannelStatus2 {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 8 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 8];
        raw.copy_from_slice(&payload[..8]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for EkIoAipdcChannelStatus2 {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        unimplemented!()
    }
    fn is_extended(&self) -> bool {
        match self.id() {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for EkIoAipdcChannelStatus2 {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("EkIoAipdcChannelStatus2")
                .field("module_address", &self.module_address())
                .field("channel_number", &self.channel_number())
                .field("current", &self.current())
                .field("power", &self.power())
                .finish()
        } else {
            f.debug_tuple("EkIoAipdcChannelStatus2").field(&self.raw).finish()
        }
    }
}
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CanError {
    UnknownMessageId(embedded_can::Id),
    /// Signal parameter is not within the range
    /// defined in the dbc
    ParameterOutOfRange {
        /// dbc message id
        message_id: embedded_can::Id,
    },
    InvalidPayloadSize,
    /// Multiplexor value not defined in the dbc
    InvalidMultiplexor {
        /// dbc message id
        message_id: embedded_can::Id,
        /// Multiplexor value not defined in the dbc
        multiplexor: u16,
    },
}
impl core::fmt::Display for CanError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl core::error::Error for CanError {}
