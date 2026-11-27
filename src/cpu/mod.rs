pub mod opcodes;

use crate::utils::{ByteOpU8, ByteOpU16};

#[derive(Copy, Clone, PartialEq, Eq)]
pub enum Reg {
    A,
    F,
    B,
    C,
    D,
    E,
    H,
    L,
    HL,
}

#[derive(Copy, Clone, PartialEq, Eq)]
pub enum Reg16 {
    AF,
    BC,
    DE,
    HL,
    SP,
    PC,
}

#[derive(Copy, Clone, PartialEq, Eq)]
pub enum Flag {
    /// Zero
    Z,
    /// Negative
    N,
    /// Half-Carry
    H,
    /// Carry
    C,
}

struct Regs {
    a: u8,
    f: u8,
    b: u8,
    c: u8,
    d: u8,
    e: u8,
    h: u8,
    l: u8,
    sp: u16,
    pc: u16,
}

pub struct Cpu {
    regs: Regs,
}

impl Cpu {
    pub fn write_r8(&mut self, reg: Reg, val: u8) {
        match reg {
            Reg::A => self.regs.a = val,
            Reg::F => self.regs.f = val,
            Reg::B => self.regs.b = val,
            Reg::C => self.regs.c = val,
            Reg::D => self.regs.d = val,
            Reg::E => self.regs.e = val,
            Reg::H => self.regs.h = val,
            Reg::L => self.regs.l = val,
            Reg::HL => {
                let addr = self.regs.h.merge(self.regs.l);
                self.write_ram(addr, val);
            }
        }
    }

    pub fn write_r16(&mut self, reg: Reg16, val: u16) {
        match reg {
            Reg16::AF => {
                self.regs.a = val.high_byte();
                self.regs.f = val.low_byte();
            }
            Reg16::BC => {
                self.regs.b = val.high_byte();
                self.regs.c = val.low_byte();
            }
            Reg16::DE => {
                self.regs.d = val.high_byte();
                self.regs.e = val.low_byte();
            }
            Reg16::HL => {
                self.regs.h = val.high_byte();
                self.regs.l = val.low_byte();
            }
            Reg16::SP => self.regs.sp = val,
            Reg16::PC => self.regs.pc = val,
        }
    }

    pub fn read_r8(&self, reg: Reg) -> u8 {
        match reg {
            Reg::A => self.regs.a,
            Reg::F => self.regs.f,
            Reg::B => self.regs.b,
            Reg::C => self.regs.c,
            Reg::D => self.regs.d,
            Reg::E => self.regs.e,
            Reg::H => self.regs.h,
            Reg::L => self.regs.l,
            Reg::HL => {
                let addr = self.regs.h.merge(self.regs.l);
                self.read_ram(addr)
            }
        }
    }

    pub fn read_r16(&self, reg: Reg16) -> u16 {
        match reg {
            Reg16::AF => self.regs.a.merge(self.regs.b),
            Reg16::BC => self.regs.b.merge(self.regs.c),
            Reg16::DE => self.regs.d.merge(self.regs.e),
            Reg16::HL => self.regs.h.merge(self.regs.l),
            Reg16::SP => self.regs.sp,
            Reg16::PC => self.regs.pc,
        }
    }

    pub fn dec_r16(&mut self, r: Reg16) {
        let val = self.read_r16(r);
        let dec = val.wrapping_sub(1);
        self.write_r16(r, dec);
    }

    pub fn inc_r16(&mut self, r: Reg16) {
        let val = self.read_r16(r);
        let dec = val.wrapping_add(1);
        self.write_r16(r, dec);
    }

    pub fn dec_r8(&mut self, r: Reg) {
        let val = self.read_r8(r);
        let dec = val.wrapping_sub(1);
        let set_h = val.check_h_borrow(1);

        self.write_r8(r, dec);
        self.set_flag(Flag::N, true);
        self.set_flag(Flag::Z, dec == 0);
        self.set_flag(Flag::H, set_h);
    }

    pub fn inc_r8(&mut self, r: Reg) {
        let val = self.read_r8(r);
        let inc = val.wrapping_add(1);
        let set_h = val.check_h_carry(1);

        self.write_r8(r, inc);
        self.set_flag(Flag::N, true);
        self.set_flag(Flag::Z, inc == 0);
        self.set_flag(Flag::H, set_h);
    }

    fn get_flag(&self, flag: Flag) -> bool {
        match flag {
            Flag::Z => self.regs.f & 0b1000_0000 != 0,
            Flag::N => self.regs.f & 0b0100_0000 != 0,
            Flag::H => self.regs.f & 0b0010_0000 != 0,
            Flag::C => self.regs.f & 0b0001_0000 != 0,
        }
    }

    fn set_flag(&mut self, flag: Flag, enabled: bool) {
        if enabled {
            match flag {
                Flag::Z => self.regs.f |= 0b1000_0000,
                Flag::N => self.regs.f |= 0b0100_0000,
                Flag::H => self.regs.f |= 0b0010_0000,
                Flag::C => self.regs.f |= 0b0001_0000,
            }
        } else {
            match flag {
                Flag::Z => self.regs.f &= 0b0111_1111,
                Flag::N => self.regs.f &= 0b1011_1111,
                Flag::H => self.regs.f &= 0b1101_1111,
                Flag::C => self.regs.f &= 0b1110_1111,
            }
        }
    }

    pub fn fetch(&mut self) -> u8 {
        let val = self.read_ram(self.regs.pc);
        self.regs.pc += 1;
        val
    }

    pub fn fetch_16(&mut self) -> u16 {
        let low = self.fetch();
        let high = self.fetch();
        high.merge(low)
    }

    pub fn pop(&mut self) -> u16 {
        assert_ne!(self.regs.sp, 0xFFFE, "Trying to pop when the stack is empty");
        let low = self.read_ram(self.regs.sp);
        let high = self.read_ram(self.regs.sp + 1);

        let val = high.merge(low);

        self.regs.sp += 2;

        val
    }

    pub fn push(&mut self, val: u16) {
        assert_ne!(self.regs.sp, 0xFF80, "Trying to push when the stack is full");
        self.regs.sp -= 2;
        self.write_ram(self.regs.sp, val.low_byte());
        self.write_ram(self.regs.sp + 1, val.high_byte());
    }

    pub fn and_a_u8(&mut self, val: u8) {
        let mut a = self.read_r8(Reg::A);
        a &= val;

        self.write_r8(Reg::A, a);
        self.set_flag(Flag::Z, a == 0);
        self.set_flag(Flag::N, false);
        self.set_flag(Flag::H, true);
        self.set_flag(Flag::C, false);
    }

    pub fn or_a_u8(&mut self, val: u8) {
        let mut a = self.read_r8(Reg::A);
        a |= val;

        self.write_r8(Reg::A, a);
        self.set_flag(Flag::Z, a == 0);
        self.set_flag(Flag::N, false);
        self.set_flag(Flag::H, false);
        self.set_flag(Flag::C, false);
    }

    pub fn xor_a_u8(&mut self, val: u8) {
        let mut a = self.read_r8(Reg::A);
        a ^= val;

        self.write_r8(Reg::A, a);
        self.set_flag(Flag::Z, a == 0);
        self.set_flag(Flag::N, false);
        self.set_flag(Flag::H, false);
        self.set_flag(Flag::C, false);
    }

    pub fn cp_a_u8(&mut self, val: u8) {
        let a = self.read_r8(Reg::A);
        let set_h = a.check_h_borrow(val);

        self.set_flag(Flag::Z, a == val);
        self.set_flag(Flag::N, true);
        self.set_flag(Flag::H, set_h);
        self.set_flag(Flag::C, a < val);
    }

    pub fn add_r16(&mut self, dst_r: Reg16, src_r: Reg16) {
        let dst = self.read_r16(dst_r);
        let src = self.read_r16(src_r);
        let res = dst.overflowing_add(src);
        let set_h = dst.check_h_carry(src);

        self.write_r16(dst_r, res.0);
        self.set_flag(Flag::N, false);
        self.set_flag(Flag::H, set_h);
        self.set_flag(Flag::C, res.1);
    }

    pub fn sub_r16(&mut self, dst_r: Reg16, src_r: Reg16) {
        let dst = self.read_r16(dst_r);
        let src = self.read_r16(src_r);
        let res = dst.overflowing_sub(src);
        let set_h = dst.check_h_borrow(src);

        self.write_r16(dst_r, res.0);
        self.set_flag(Flag::N, true);
        self.set_flag(Flag::H, set_h);
        self.set_flag(Flag::C, res.1);
    }

    pub fn add_a_u8(&mut self, val: u8, adc: bool) {
        let mut carry = 0;
        if adc && self.get_flag(Flag::C) {
            carry = 1;
        }
        let a = self.read_r8(Reg::A);
        let result1 = a.overflowing_add(val);
        let h_check1 = a.check_h_carry(val);
        let result2 = result1.0.overflowing_add(carry);
        let h_check2 = result1.0.check_h_carry(carry);
        let set_h = h_check1 || h_check2;
        let set_c = result1.1 || result2.1;

        self.set_flag(Flag::N, false);
        self.set_flag(Flag::Z, result2.0 == 0);
        self.set_flag(Flag::H, set_h);
        self.set_flag(Flag::C, set_c);

        self.write_r8(Reg::A, result2.0);
    }

    pub fn sub_a_u8(&mut self, val: u8, adc: bool) {
        let mut carry = 0;
        if adc && self.get_flag(Flag::C) {
            carry = 1;
        }
        let a = self.read_r8(Reg::A);
        let result1 = a.overflowing_sub(val);
        let h_check1 = a.check_h_borrow(val);
        let result2 = result1.0.overflowing_sub(carry);
        let h_check2 = result1.0.check_h_borrow(carry);
        let set_h = h_check1 || h_check2;
        let set_c = result1.1 || result2.1;

        self.set_flag(Flag::N, true);
        self.set_flag(Flag::C, set_c);
        self.set_flag(Flag::H, set_h);
        self.set_flag(Flag::Z, result2.0 == 0);

        self.write_r8(Reg::A, result2.0);
    }

    pub fn get_pc(&self) -> u16 {
        self.regs.pc
    }

    pub fn set_pc(&mut self, val: u16) {
        self.regs.pc = val;
    }

    pub fn read_ram(&self, addr: u16) -> u8 {
        todo!()
    }

    pub fn write_ram(&self, addr: u16, val: u8) {
        todo!()
    }
}
