use crate::cpu::*;
use crate::utils::*;
use crate::*;

pub type OpcodeOp = fn(&mut Cpu) -> u8;

pub const OPCODES: [OpcodeOp; 256] = [
// 0,       1,     2,     3,      4,      5,      6,     7,     8,     9,     a,     b,      c,      d,      e,     f,
    nop_00, ld_01, ld_02, inc_03, inc_04, dec_05, ld_06, todo,  ld_08, todo,  ld_0a, dec_0b, inc_0c, dec_0d, ld_0e, todo,
    todo,   ld_11, ld_12, inc_13, inc_14, dec_15, ld_16, todo,  todo,  todo,  ld_1a, dec_1b, inc_1c, dec_1d, ld_1e, todo,
    todo,   ld_21, ld_22, inc_23, inc_24, dec_25, ld_26, todo,  todo,  todo,  ld_2a, dec_2b, inc_2c, dec_2d, ld_2e, todo,
    todo,   ld_31, ld_32, inc_33, inc_34, dec_35, ld_36, todo,  todo,  todo,  ld_3a, dec_3b, inc_3c, dec_3d, ld_3e, todo,
    ld_40,  ld_41, ld_42, ld_43,  ld_44,  ld_45,  ld_46, ld_47, ld_48, ld_49, ld_4a, ld_4b,  ld_4c,  ld_4d,  ld_4e, ld_4f,
    ld_50,  ld_51, ld_52, ld_53,  ld_54,  ld_55,  ld_56, ld_57, ld_58, ld_59, ld_5a, ld_5b,  ld_5c,  ld_5d,  ld_5e, ld_5f,
    ld_60,  ld_61, ld_62, ld_63,  ld_64,  ld_65,  ld_66, ld_67, ld_68, ld_69, ld_6a, ld_6b,  ld_6c,  ld_6d,  ld_6e, ld_6f,
    ld_70,  ld_71, ld_72, ld_73,  ld_74,  ld_75,  todo,  ld_77, ld_78, ld_79, ld_7a, ld_7b,  ld_7c,  ld_7d,  ld_7e, ld_7f,
    todo,   todo,  todo,  todo,   todo,   todo,   todo,  todo,  todo,  todo,  todo,  todo,   todo,   todo,   todo,  todo,
    todo,   todo,  todo,  todo,   todo,   todo,   todo,  todo,  todo,  todo,  todo,  todo,   todo,   todo,   todo,  todo, 
    todo,   todo,  todo,  todo,   todo,   todo,   todo,  todo,  todo,  todo,  todo,  todo,   todo,   todo,   todo,  todo, 
    todo,   todo,  todo,  todo,   todo,   todo,   todo,  todo,  todo,  todo,  todo,  todo,   todo,   todo,   todo,  todo,
    todo,   todo,  todo,  todo,   todo,   todo,   todo,  todo,  todo,  todo,  todo,  todo,   todo,   todo,   todo,  todo,
    todo,   todo,  todo,  todo,   todo,   todo,   todo,  todo,  todo,  todo,  todo,  todo,   todo,   todo,   todo,  todo,
    ld_e0,  todo,  ld_e2, todo,   todo,   todo,   todo,  todo,  todo,  todo,  ld_ea, todo,   todo,   todo,   todo,  todo,
    ld_f0,  todo,  ld_f2, todo,   todo,   todo,   todo,  todo,  todo,  ld_f9, ld_fa, todo,   todo,   todo,   todo,  todo,
];

pub fn execute(cpu: &mut Cpu) -> u8 {
    let op_idx = cpu.fetch();
    OPCODES[op_idx as usize](cpu)
}

fn nop_00(_: &mut Cpu) -> u8 {
    0
}

fn todo(_: &mut Cpu) -> u8 {
    todo!()
}
fn_ld!(ld_08, (u16), r16: Reg16::SP, 2);

fn_ld!(ld_f9, r16: Reg16::SP, r16: Reg16::HL, 2);
fn_ld!(ld_fa, r8: Reg::A, (u16), 4);
fn_ld!(ld_ea, (u16), r8: Reg::A, 4);

fn_ld!(ld_0e, r8: Reg::C, u8, 2);
fn_ld!(ld_1e, r8: Reg::E, u8, 2);
fn_ld!(ld_2e, r8: Reg::L, u8, 2);
fn_ld!(ld_3e, r8: Reg::A, u8, 2);

fn_ld!(ld_0a, r8: Reg::A, rptr: Reg16::BC, 2);
fn_ld!(ld_1a, r8: Reg::A, rptr: Reg16::DE, 2);
fn_ld!(ld_2a, r8: Reg::A, rptr+: Reg16::HL, 2);
fn_ld!(ld_3a, r8: Reg::A, rptr-: Reg16::HL, 2);

fn_ld!(ld_e0, (FF00+u8), r8: Reg::A, 3);
fn_ld!(ld_f0, r8: Reg::A, (FF00+u8), 3);

fn_ld!(ld_e2, (FF00+Reg::C), r8: Reg::C, 2);
fn_ld!(ld_f2, r8: Reg::C, (FF00+Reg::C), 2);

fn_ld!(ld_02, rptr: Reg16::BC, r8: Reg::A, 2);
fn_ld!(ld_12, rptr: Reg16::DE, r8: Reg::A, 2);
fn_ld!(ld_22, rptr+: Reg16::HL, r8: Reg::A, 2);
fn_ld!(ld_32, rptr-: Reg16::HL, r8: Reg::A, 2);

fn_ld!(ld_01, r16: Reg16::HL, u16, 3);
fn_ld!(ld_11, r16: Reg16::DE, u16, 3);
fn_ld!(ld_21, r16: Reg16::HL, u16, 3);
fn_ld!(ld_31, r16: Reg16::SP, u16, 3);

fn_ld!(ld_06, r8: Reg::B, u8, 2);
fn_ld!(ld_16, r8: Reg::D, u8, 2);
fn_ld!(ld_26, r8: Reg::H, u8, 2);
fn_ld!(ld_36, r8: Reg::HL, u8, 2);

fn_ld!(ld_40, r8: Reg::B, r8: Reg::B, 1);
fn_ld!(ld_50, r8: Reg::D, r8: Reg::B, 1);
fn_ld!(ld_60, r8: Reg::H, r8: Reg::B, 1);
fn_ld!(ld_70, r8: Reg::HL, r8: Reg::B, 2);

fn_ld!(ld_41, r8: Reg::B, r8: Reg::C, 1);
fn_ld!(ld_51, r8: Reg::D, r8: Reg::C, 1);
fn_ld!(ld_61, r8: Reg::H, r8: Reg::C, 1);
fn_ld!(ld_71, r8: Reg::HL,r8:  Reg::C, 2);

fn_ld!(ld_42, r8: Reg::B, r8: Reg::D, 1);
fn_ld!(ld_52, r8: Reg::D, r8: Reg::D, 1);
fn_ld!(ld_62, r8: Reg::H, r8: Reg::D, 1);
fn_ld!(ld_72, r8: Reg::HL,r8:  Reg::D, 2);

fn_ld!(ld_43, r8: Reg::B, r8: Reg::E, 1);
fn_ld!(ld_53, r8: Reg::D, r8: Reg::E, 1);
fn_ld!(ld_63, r8: Reg::H, r8: Reg::E, 1);
fn_ld!(ld_73, r8: Reg::HL,r8:  Reg::E, 2);

fn_ld!(ld_44, r8: Reg::B, r8: Reg::H, 1);
fn_ld!(ld_54, r8: Reg::D, r8: Reg::H, 1);
fn_ld!(ld_64, r8: Reg::H, r8: Reg::H, 1);
fn_ld!(ld_74, r8: Reg::HL,r8:  Reg::H, 2);

fn_ld!(ld_45, r8: Reg::B, r8: Reg::L, 1);
fn_ld!(ld_55, r8: Reg::D, r8: Reg::L, 1);
fn_ld!(ld_65, r8: Reg::H, r8: Reg::L, 1);
fn_ld!(ld_75, r8: Reg::HL,r8:  Reg::L, 2);

fn_ld!(ld_46, r8: Reg::B, r8: Reg::HL, 2);
fn_ld!(ld_56, r8: Reg::D, r8: Reg::HL, 2);
fn_ld!(ld_66, r8: Reg::H, r8: Reg::HL, 2);

fn_ld!(ld_47, r8: Reg::B, r8: Reg::A, 1);
fn_ld!(ld_57, r8: Reg::D, r8: Reg::A, 1);
fn_ld!(ld_67, r8: Reg::H, r8: Reg::A, 1);
fn_ld!(ld_77, r8: Reg::HL,r8:  Reg::A, 2);

fn_ld!(ld_48, r8: Reg::C, r8: Reg::B, 1);
fn_ld!(ld_58, r8: Reg::E, r8: Reg::B, 1);
fn_ld!(ld_68, r8: Reg::L, r8: Reg::B, 1);
fn_ld!(ld_78, r8: Reg::A, r8: Reg::B, 1);

fn_ld!(ld_49, r8: Reg::C, r8: Reg::C, 1);
fn_ld!(ld_59, r8: Reg::E, r8: Reg::C, 1);
fn_ld!(ld_69, r8: Reg::L, r8: Reg::C, 1);
fn_ld!(ld_79, r8: Reg::A, r8: Reg::C, 1);

fn_ld!(ld_4a, r8: Reg::C, r8: Reg::D, 1);
fn_ld!(ld_5a, r8: Reg::E, r8: Reg::D, 1);
fn_ld!(ld_6a, r8: Reg::L, r8: Reg::D, 1);
fn_ld!(ld_7a, r8: Reg::A, r8: Reg::D, 1);

fn_ld!(ld_4b, r8: Reg::C, r8: Reg::E, 1);
fn_ld!(ld_5b, r8: Reg::E, r8: Reg::E, 1);
fn_ld!(ld_6b, r8: Reg::L, r8: Reg::E, 1);
fn_ld!(ld_7b, r8: Reg::A, r8: Reg::E, 1);

fn_ld!(ld_4c, r8: Reg::C, r8: Reg::H, 1);
fn_ld!(ld_5c, r8: Reg::E, r8: Reg::H, 1);
fn_ld!(ld_6c, r8: Reg::L, r8: Reg::H, 1);
fn_ld!(ld_7c, r8: Reg::A, r8: Reg::H, 1);

fn_ld!(ld_4d, r8: Reg::C, r8: Reg::L, 1);
fn_ld!(ld_5d, r8: Reg::E, r8: Reg::L, 1);
fn_ld!(ld_6d, r8: Reg::L, r8: Reg::L, 1);
fn_ld!(ld_7d, r8: Reg::A, r8: Reg::L, 1);

fn_ld!(ld_4e, r8: Reg::C, r8: Reg::HL, 2);
fn_ld!(ld_5e, r8: Reg::E, r8: Reg::HL, 2);
fn_ld!(ld_6e, r8: Reg::L, r8: Reg::HL, 2);
fn_ld!(ld_7e, r8: Reg::A, r8: Reg::HL, 2);

fn_ld!(ld_4f, r8: Reg::C, r8: Reg::A, 1);
fn_ld!(ld_5f, r8: Reg::E, r8: Reg::A, 1);
fn_ld!(ld_6f, r8: Reg::L, r8: Reg::A, 1);
fn_ld!(ld_7f, r8: Reg::A, r8: Reg::A, 1);

fn_inc!(inc_03, r16: Reg16::BC, 2);
fn_inc!(inc_13, r16: Reg16::DE, 2);
fn_inc!(inc_23, r16: Reg16::HL, 2);
fn_inc!(inc_33, r16: Reg16::SP, 2);

fn_inc!(inc_04, r8: Reg::B, 1);
fn_inc!(inc_14, r8: Reg::D, 1);
fn_inc!(inc_24, r8: Reg::H, 1);
fn_inc!(inc_34, r8: Reg::HL, 3);

fn_dec!(dec_05, r8: Reg::B, 1);
fn_dec!(dec_15, r8: Reg::D, 1);
fn_dec!(dec_25, r8: Reg::H, 1);
fn_dec!(dec_35, r8: Reg::HL, 3);

fn_dec!(dec_0b, r16: Reg16::BC, 2);
fn_dec!(dec_1b, r16: Reg16::DE, 2);
fn_dec!(dec_2b, r16: Reg16::HL, 2);
fn_dec!(dec_3b, r16: Reg16::SP, 2);

fn_inc!(inc_0c, r8: Reg::C, 1);
fn_inc!(inc_1c, r8: Reg::E, 1);
fn_inc!(inc_2c, r8: Reg::L, 1);
fn_inc!(inc_3c, r8: Reg::A, 1);

fn_dec!(dec_0d, r8: Reg::C, 1);
fn_dec!(dec_1d, r8: Reg::E, 1);
fn_dec!(dec_2d, r8: Reg::L, 1);
fn_dec!(dec_3d, r8: Reg::A, 1);

#[macro_use]
mod macros {
    #[macro_export]
    macro_rules! fn_ld_r8_r8 {
        ($name:ident, $dest:expr, $src:expr, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> u8 {
                if $dest != $src {
                    let val = cpu.read_r8($src);
                    cpu.write_r8($dest, val);
                }
                $cycle
            }
        };
    }

    #[macro_export]
    macro_rules! fn_ld {
        ($name:ident, (u16), r8: $src:expr, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> u8 {
                let val = cpu.read_r8($src);
                let addr = cpu.fetch_16();
                cpu.write_ram(addr, val);
                $cycle
            }
        };
        ($name:ident, r8: $src:expr, (u16), $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> u8 {
                let addr = cpu.fetch_16();
                let val = cpu.read_ram(addr);
                cpu.write_r8($src, val);
                $cycle
            }
        };
        ($name:ident, r16: $dest:expr, r16: $src:expr, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> u8 {
                let val = cpu.read_r16($src);
                cpu.write_r16($dest, val);
                $cycle
            }
        };
        ($name:ident, rptr: $dest:expr, r8: $src:expr, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> u8 {
                let val = cpu.read_r8($src);
                let addr = cpu.read_r16($dest);
                cpu.write_ram(addr, val);
                $cycle
            }
        };
        ($name:ident, rptr: $dest:expr, r16: $src:expr, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> u8 {
                let val = cpu.read_r16($src);
                let addr = cpu.read_r16($dest);
                cpu.write_ram(addr, val.low_byte());
                cpu.write_ram(addr + 1, val.high_byte());
                $cycle
            }
        };
        ($name:ident, (u16), r16: $src:expr, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> u8 {
                let val = cpu.read_r16($src);
                let addr = cpu.fetch_16();
                cpu.write_ram(addr, val.low_byte());
                cpu.write_ram(addr + 1, val.high_byte());
                $cycle
            }
        };
        ($name:ident, r8: $dest:expr, rptr: $src:expr, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> u8 {
                let addr = cpu.read_r16($src);
                let val = cpu.read_ram(addr);
                cpu.write_r8($dest, val);
                $cycle
            }
        };
        ($name:ident, r8: $dest:expr, rptr+: $src:expr, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> u8 {
                let addr = cpu.read_r16($src);
                let val = cpu.read_ram(addr);
                cpu.write_r16($src, addr.wrapping_add(1));
                cpu.write_r8($dest, val);
                $cycle
            }
        };
        ($name:ident, r8: $dest:expr, rptr-: $src:expr, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> u8 {
                let addr = cpu.read_r16($src);
                let val = cpu.read_ram(addr);
                cpu.write_r16($src, addr.wrapping_sub(1));
                cpu.write_r8($dest, val);
                $cycle
            }
        };
        ($name:ident, rptr+: $dest:expr, r16: $src:expr, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> u8 {
                let val = cpu.read_r16($src);
                let addr = cpu.read_r16($dest);
                cpu.write_ram(addr, val.low_byte());
                cpu.write_ram(addr + 1, val.high_byte());
                cpu.write_r16($dest, addr.wrapping_add(1));
                $cycle
            }
        };
        ($name:ident, rptr-: $dest:expr, r16: $src:expr, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> u8 {
                let val = cpu.read_r16($src);
                let addr = cpu.read_r16($dest);
                cpu.write_ram(addr, val.low_byte());
                cpu.write_ram(addr + 1, val.high_byte());
                cpu.write_r16($dest, addr.wrapping_sub(1));
                $cycle
            }
        };
        ($name:ident, rptr-: $dest:expr, r8: $src:expr, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> u8 {
                let val = cpu.read_r8($src);
                let addr = cpu.read_r16($dest);
                cpu.write_ram(addr, val);
                cpu.write_r16($dest, addr.wrapping_sub(1));
                $cycle
            }
        };
        ($name:ident, rptr+: $dest:expr, r8: $src:expr, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> u8 {
                let val = cpu.read_r8($src);
                let addr = cpu.read_r16($dest);
                cpu.write_ram(addr, val);
                cpu.write_r16($dest, addr.wrapping_add(1));
                $cycle
            }
        };
        ($name:ident, r16: $dest:expr, u16, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> u8 {
                let val = cpu.fetch_16();
                cpu.write_r16($dest, val);
                $cycle
            }
        };
        ($name:ident, r8: $dest:expr, u8, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> u8 {
                let val = cpu.fetch();
                cpu.write_r8($dest, val);
                $cycle
            }
        };
        ($name:ident, (FF00+u8), r8: $src:expr, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> u8 {
                let val = cpu.read_r8($src);
                let addr = cpu.fetch() as u16 + 0xFF;
                cpu.write_ram(addr, val);
                $cycle
            }
        };
        ($name:ident, r8: $dest:expr, (FF00+u8), $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> u8 {
                let addr = cpu.fetch() as u16 + 0xFF00;
                let val = cpu.read_ram(addr);
                cpu.write_r8($dest, val);
                $cycle
            }
        };
        ($name:ident, (FF00+$dest:expr), r8: $src:expr, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> u8 {
                let val = cpu.read_r8($src);
                let addr = cpu.read_r8($dest) as u16 + 0xFF00;
                cpu.write_ram(addr, val);
                $cycle
            }
        };
        ($name:ident, r8: $dest:expr, (FF00+$src:expr), $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> u8 {
                let addr = cpu.read_r8($src) as u16 + 0xFF00;
                let val = cpu.read_ram(addr);
                cpu.write_r8($dest, val);
                $cycle
            }
        };
        ($name:ident, r8: $dest:expr, r8: $src:expr, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> u8 {
                let val = cpu.read_r8($src);
                cpu.write_r8($dest, val);
                $cycle
            }
        };
    }

    #[macro_export]
    macro_rules! fn_inc {
        ($name:ident, r8: $reg:expr, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> u8 {
                cpu.inc_r8($reg);
                $cycle
            }
        };
        ($name:ident, r16: $reg:expr, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> u8 {
                cpu.inc_r16($reg);
                $cycle
            }
        };
    }

    #[macro_export]
    macro_rules! fn_dec {
        ($name:ident, r8: $reg:expr, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> u8 {
                cpu.dec_r8($reg);
                $cycle
            }
        };

        ($name:ident, r16: $reg:expr, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> u8 {
                cpu.dec_r16($reg);
                $cycle
            }
        };
    }
}
