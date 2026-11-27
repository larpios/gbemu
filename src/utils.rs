pub const SCREEN_WIDTH: usize = 160;
pub const SCREEN_HEIGHT: usize = 144;

pub trait ByteOpU8 {
    fn merge(&self, other: u8) -> u16;
    fn check_c_carry(&self, other: u8) -> bool;
    fn check_c_borrow(&self, other: u8) -> bool;
    fn check_h_carry(&self, other: u8) -> bool;
    fn check_h_borrow(&self, other: u8) -> bool;
}
pub trait ByteOpU16 {
    fn high_byte(&self) -> u8;
    fn low_byte(&self) -> u8;
    fn check_c_carry(&self, other: u16) -> bool;
    fn check_c_borrow(&self, other: u16) -> bool;
    fn check_h_carry(&self, other: u16) -> bool;
    fn check_h_borrow(&self, other: u16) -> bool;
}

impl ByteOpU16 for u16 {
    fn high_byte(&self) -> u8 {
        ((*self & 0xFF00) >> 8) as u8
    }
    fn low_byte(&self) -> u8 {
        (*self & 0xFF) as u8
    }
    fn check_c_carry(&self, other: u16) -> bool {
        self.checked_add(other).is_none()
    }
    fn check_c_borrow(&self, other: u16) -> bool {
        self.checked_sub(other).is_none()
    }
    fn check_h_carry(&self, other: u16) -> bool {
        ((self & 0xFFF) + (other & 0xFFF)) & 0xF00 != 0
    }
    fn check_h_borrow(&self, other: u16) -> bool {
        (self & 0xFFF).checked_sub(other & 0xFFF).is_none()
    }
}

impl ByteOpU8 for u8 {
    fn merge(&self, other: u8) -> u16 {
        (*self as u16) << 8 | other as u16
    }
    fn check_c_carry(&self, other: u8) -> bool {
        self.checked_add(other).is_none()
    }
    fn check_c_borrow(&self, other: u8) -> bool {
        self.checked_sub(other).is_none()
    }
    fn check_h_carry(&self, other: u8) -> bool {
        ((self & 0xF) + (other & 0xF)) & 0xF0 != 0
    }
    fn check_h_borrow(&self, other: u8) -> bool {
        (self & 0xF).checked_sub(other & 0xF).is_none()
    }
}

pub trait BitOp {
    fn get_bit_at(&self, bit: u8) -> bool;
    fn set_bit_at(&mut self, bit: u8, set: bool);
}

macro_rules! impl_bitops {
    ($T:ty) => {
        impl BitOp for $T {
            fn get_bit_at(&self, bit: u8) -> bool {
                let mask = 0b1 << bit;
                (self & mask) != 0
            }

            fn set_bit_at(&mut self, bit: u8, set: bool) {
                let mask = 0b1 << bit;
                if set {
                    *self |= mask;
                } else {
                    *self &= !mask;
                }
            }
        }
    }
}

impl_bitops!(u8);
impl_bitops!(u16);
