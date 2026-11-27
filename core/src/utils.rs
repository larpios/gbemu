use std::ops::{AddAssign, SubAssign};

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
    };
}

impl_bitops!(u8);
impl_bitops!(u16);

#[derive(Clone, Copy)]
pub enum Cycle {
    Machine(usize),
    Clock(usize),
}

impl Cycle {
    pub fn get_inner_mut(&mut self) -> &mut usize {
        match self {
            Self::Machine(cycles) => cycles,
            Self::Clock(cycles) => cycles,
        }
    }

    pub fn get_inner(&self) -> usize {
        match self {
            Self::Machine(cycles) => *cycles,
            Self::Clock(cycles) => *cycles,
        }
    }

    pub fn machine(cycles: usize) -> Self {
        Self::Machine(cycles)
    }

    pub fn clock(cycles: usize) -> Self {
        Self::Clock(cycles)
    }

    pub fn to_clock(&self) -> Self {
        match self {
            Self::Machine(..) => self.switch_mode(),
            Self::Clock(..) => *self,
        }
    }

    pub fn as_machine(&self) -> usize {
        self.to_machine().get_inner()
    }

    pub fn as_clock(&self) -> usize {
        self.to_clock().get_inner()
    }

    pub fn to_machine(&self) -> Self {
        match self {
            Self::Machine(..) => *self,
            Self::Clock(..) => self.switch_mode(),
        }
    }

    pub fn is_machine(&self) -> bool {
        matches!(self, Self::Machine(..))
    }

    pub fn is_clock(&self) -> bool {
        matches!(self, Self::Clock(..))
    }

    pub fn switch_mode(&self) -> Self {
        match self {
            Self::Machine(cycles) => Self::Clock(cycles * 4),
            Self::Clock(cycles) => Self::Machine(cycles / 4),
        }
    }
}

impl AddAssign for Cycle {
    fn add_assign(&mut self, rhs: Self) {
        match self {
            Self::Machine(my) => {
                *my += rhs.to_machine().get_inner();
            }
            Self::Clock(my) => {
                *my += rhs.to_clock().get_inner();
            }
        }
    }
}

impl SubAssign for Cycle {
    fn sub_assign(&mut self, rhs: Self) {
        match self {
            Self::Machine(my) => {
                *my -= rhs.to_machine().get_inner();
            }
            Self::Clock(my) => {
                *my -= rhs.to_clock().get_inner();
            }
        }
    }
}

impl PartialEq for Cycle {
    fn eq(&self, other: &Self) -> bool {
        self.as_clock() == other.as_clock()
    }
}

impl PartialOrd for Cycle {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.as_clock().cmp(&other.as_clock()))
    }
}
