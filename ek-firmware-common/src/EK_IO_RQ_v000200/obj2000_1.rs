use bitvec::{order::Lsb0, view::BitView};
use canopen_std::types::Value;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Obj2000_1 {
    pub rq0: bool,
    pub rq1: bool,
    pub rq2: bool,
    pub rq3: bool,
    pub rq4: bool,
    pub rq5: bool,
    pub rq6: bool,
    pub rq7: bool,
}

impl Obj2000_1 {
    pub const DATATYPE: canopen_std::types::DataType = canopen_std::types::DataType::Unsigned8;
}

impl From<&Obj2000_1> for Value {
    fn from(value: &Obj2000_1) -> Self {
        let mut out: u8 = 0;
        let bits = out.view_bits_mut::<Lsb0>();
        bits.set(0, value.rq0);
        bits.set(1, value.rq1);
        bits.set(2, value.rq2);
        bits.set(3, value.rq3);
        bits.set(4, value.rq4);
        bits.set(5, value.rq5);
        bits.set(6, value.rq6);
        bits.set(7, value.rq7);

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
            rq0: bits[0],
            rq1: bits[1],
            rq2: bits[2],
            rq3: bits[3],
            rq4: bits[4],
            rq5: bits[5],
            rq6: bits[6],
            rq7: bits[7],
        })
    }
}

impl TryFrom<Value> for Obj2000_1 {
    type Error = canopen_std::Error;

    fn try_from(value: Value) -> Result<Self, Self::Error> {
        Self::try_from(&value)
    }
}
