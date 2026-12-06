use bitvec::{order::Lsb0, view::BitView};
use canopen_std::types::Value;
use serde::{Deserialize, Serialize};

#[allow(non_snake_case)]
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct Obj2000_1 {
    pub CH0: bool,
    pub CH1: bool,
    pub CH2: bool,
    pub CH3: bool,
    pub CH4: bool,
    pub CH5: bool,
    pub CH6: bool,
    pub CH7: bool,
}

impl Obj2000_1 {
    pub const DATATYPE: canopen_std::types::DataType = canopen_std::types::DataType::Unsigned8;
}

impl From<&Obj2000_1> for Value {
    fn from(value: &Obj2000_1) -> Self {
        let mut out: u8 = 0;
        let bits = out.view_bits_mut::<Lsb0>();
        bits.set(0, value.CH0);
        bits.set(1, value.CH1);
        bits.set(2, value.CH2);
        bits.set(3, value.CH3);
        bits.set(4, value.CH4);
        bits.set(5, value.CH5);
        bits.set(6, value.CH6);
        bits.set(7, value.CH7);

        Value::Unsigned8(out)
    }
}

impl From<Obj2000_1> for Value {
    fn from(value: Obj2000_1) -> Self {
        Self::from(&value)
    }
}

impl TryFrom<&Value> for Obj2000_1 {
    type Error = canopen_std::Error;

    fn try_from(value: &Value) -> Result<Self, Self::Error> {
        let value = value.get_unsigned8()?;
        let bits = value.view_bits::<Lsb0>();
        Ok(Self {
            CH0: bits[0],
            CH1: bits[1],
            CH2: bits[2],
            CH3: bits[3],
            CH4: bits[4],
            CH5: bits[5],
            CH6: bits[6],
            CH7: bits[7],
        })
    }
}

impl TryFrom<Value> for Obj2000_1 {
    type Error = canopen_std::Error;

    fn try_from(value: Value) -> Result<Self, Self::Error> {
        Self::try_from(&value)
    }
}
