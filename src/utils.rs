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
