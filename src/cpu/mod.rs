pub mod opcodes;

use crate::utils::{ByteOp8, ByteOp16};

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
    Z,
    N,
    H,
    C
}

pub struct Regs {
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

    pub fn read_ram(&self, addr: u16) -> u8 {
        todo!()
    }

    pub fn write_ram(&self, addr: u16, val: u8) {
        todo!()
    }
}
