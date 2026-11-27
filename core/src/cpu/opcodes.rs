use crate::cpu::*;
use crate::utils::*;
use crate::*;

pub type OpcodeOp = fn(&mut Cpu) -> Cycle;

pub const OPCODES: [OpcodeOp; 256] = [
// 0,        1,      2,      3,       4,       5,       6,       7,       8,      9,       a,      b,         c,       d,       e,      f,
    nop_00,  ld_01,  ld_02,  inc_03,  inc_04,  dec_05,  ld_06,   rlca_07, ld_08,  add_09,  ld_0a,  dec_0b,    inc_0c,  dec_0d,  ld_0e,  rlca_0f,
    stop_10, ld_11,  ld_12,  inc_13,  inc_14,  dec_15,  ld_16,   rla_17,  jr_18,  add_19,  ld_1a,  dec_1b,    inc_1c,  dec_1d,  ld_1e,  rra_1f,
    jr_20,   ld_21,  ld_22,  inc_23,  inc_24,  dec_25,  ld_26,   daa_27,  jr_28,  add_29,  ld_2a,  dec_2b,    inc_2c,  dec_2d,  ld_2e,  cpl_2f,
    jr_30,   ld_31,  ld_32,  inc_33,  inc_34,  dec_35,  ld_36,   scf_37,  jr_38,  add_39,  ld_3a,  dec_3b,    inc_3c,  dec_3d,  ld_3e,  ccf_3f,
    ld_40,   ld_41,  ld_42,  ld_43,   ld_44,   ld_45,   ld_46,   ld_47,   ld_48,  ld_49,   ld_4a,  ld_4b,     ld_4c,   ld_4d,   ld_4e,  ld_4f,
    ld_50,   ld_51,  ld_52,  ld_53,   ld_54,   ld_55,   ld_56,   ld_57,   ld_58,  ld_59,   ld_5a,  ld_5b,     ld_5c,   ld_5d,   ld_5e,  ld_5f,
    ld_60,   ld_61,  ld_62,  ld_63,   ld_64,   ld_65,   ld_66,   ld_67,   ld_68,  ld_69,   ld_6a,  ld_6b,     ld_6c,   ld_6d,   ld_6e,  ld_6f,
    ld_70,   ld_71,  ld_72,  ld_73,   ld_74,   ld_75,   halt_76, ld_77,   ld_78,  ld_79,   ld_7a,  ld_7b,     ld_7c,   ld_7d,   ld_7e,  ld_7f,
    add_80,  add_81, add_82, add_83,  add_84,  add_85,  add_86,  add_87,  adc_88, adc_89,  adc_8a, adc_8b,    adc_8c,  adc_8d,  adc_8e, adc_8f, 
    sub_90,  sub_91, sub_92, sub_93,  sub_94,  sub_95,  sub_96,  sub_97,  sbc_98, sbc_99,  sbc_9a, sbc_9b,    sbc_9c,  sbc_9d,  sbc_9e, sbc_9f, 
    and_a0,  and_a1, and_a2, and_a3,  and_a4,  and_a5,  and_a6,  and_a7,  xor_a8, xor_a9,  xor_aa, xor_ab,    xor_ac,  xor_ad,  xor_ae, xor_af, 
    or_b0,   or_b1,  or_b2,  or_b3,   or_b4,   or_b5,   or_b6,   or_b7,   cp_b8,  cp_b9,   cp_ba,  cp_bb,     cp_bc,   cp_bd,   cp_be,  cp_bf,  
    ret_c0,  pop_c1, jp_c2,  jp_c3,   call_c4, push_c5, add_c6,  rst_c7,  ret_c8, ret_c9,  jp_ca,  prefix_cb, call_cc, call_cd, adc_ce, rst_cf,
    ret_d0,  pop_d1, jp_d2,  invalid, call_d4, push_d5, sub_d6,  rst_d7,  ret_d8, reti_d9, jp_da,  invalid,   call_dc, invalid, sbc_de, rst_df,
    ld_e0,   pop_e1, ld_e2,  invalid, invalid, push_e5, and_e6,  rst_e7,  add_e8, jp_e9,   ld_ea,  invalid,   invalid, invalid, xor_ee, rst_ef,
    ld_f0,   pop_f1, ld_f2,  di_f3,   invalid, push_f5, or_f6,   rst_f7,  ld_f8,  ld_f9,   ld_fa,  ei_fb,     invalid, invalid, cp_fe,  rst_ff,
];

pub fn execute(cpu: &mut Cpu) -> Cycle {
    let op_idx = cpu.fetch();
    OPCODES[op_idx as usize](cpu)
}

fn prefix_cb(cpu: &mut Cpu) -> Cycle {
    let cb_index = cpu.fetch();
    execute_cb(cpu, cb_index)
}

fn get_cb_reg(op: u8) -> Reg {
    match op & 0b111 {
        0 => Reg::B,
        1 => Reg::C,
        2 => Reg::D,
        3 => Reg::E,
        4 => Reg::H,
        5 => Reg::L,
        6 => Reg::HL,
        7 => Reg::A,
        _ => unreachable!(),
    }
}

fn execute_cb(cpu: &mut Cpu, op: u8) -> Cycle {
    // 0x00-0x07 -> RLC
    // 0x08-0x0F -> RRC
    // 0x10-0x17 -> RL
    // 0x18-0x1F -> RR
    // 0x20-0x27 -> SLA
    // 0x28-0x2F -> SRA
    // 0x30-0x37 -> SWAP
    // 0x38-0x3F -> SRL
    // 0x40-0x7F -> BIT
    // 0x80-0xBF -> RES
    // 0xC0-0xFF -> SET

    let cb_reg = get_cb_reg(op);
    let mut ret = if cb_reg == Reg::HL { 4 } else { 2 };
    match op {
        0x00..=0x07 => {
            cpu.rotate_left(cb_reg, true);
        }
        0x08..=0x0F => {
            cpu.rotate_right(cb_reg, true);
        }
        0x10..=0x17 => {
            cpu.rotate_left(cb_reg, false);
        }
        0x18..=0x1F => {
            cpu.rotate_right(cb_reg, false);
        }
        0x20..=0x27 => cpu.shift_left(cb_reg),
        0x28..=0x2F => {
            cpu.shift_right(cb_reg, true);
        }
        0x30..=0x37 => {
            cpu.swap_nibbles(cb_reg);
        }
        0x38..=0x3F => {
            cpu.shift_right(cb_reg, false);
        }
        0x40..=0x7F => {
            let target = (op & 0b111000) >> 3;
            cpu.test_bit(cb_reg, target);
            if cb_reg == Reg::HL {
                ret = 3
            }
        }
        0x80..=0xBF => {
            let target = (op & 0b111000) >> 3;
            cpu.write_bit(cb_reg, target, false);
        }
        0xC0..=0xFF => {
            let target = (op & 0b111000) >> 3;
            cpu.write_bit(cb_reg, target, true);
        }
    }
    Cycle::machine(ret)
}

fn nop_00(_: &mut Cpu) -> Cycle {
    Cycle::machine(1)
}

fn invalid(_: &mut Cpu) -> Cycle {
    panic!("Invalid opcode");
}

fn rlca_07(cpu: &mut Cpu) -> Cycle {
    cpu.rotate_left(Reg::A, false);
    cpu.set_flag(Flag::Z, false);
    Cycle::machine(1)
}

fn rlca_0f(cpu: &mut Cpu) -> Cycle {
    cpu.rotate_right(Reg::A, false);
    cpu.set_flag(Flag::Z, false);
    Cycle::machine(1)
}

fn rla_17(cpu: &mut Cpu) -> Cycle {
    cpu.rotate_left(Reg::A, true);
    cpu.set_flag(Flag::Z, false);
    Cycle::machine(1)
}

fn rra_1f(cpu: &mut Cpu) -> Cycle {
    cpu.rotate_right(Reg::A, true);
    cpu.set_flag(Flag::Z, false);
    Cycle::machine(1)
}

fn scf_37(cpu: &mut Cpu) -> Cycle {
    cpu.set_flag(Flag::N, false);
    cpu.set_flag(Flag::H, false);
    cpu.set_flag(Flag::C, true);
    Cycle::machine(1)
}

fn ccf_3f(cpu: &mut Cpu) -> Cycle {
    let c = cpu.get_flag(Flag::C);
    cpu.set_flag(Flag::N, false);
    cpu.set_flag(Flag::H, false);
    cpu.set_flag(Flag::C, !c);
    Cycle::machine(1)
}

fn cpl_2f(cpu: &mut Cpu) -> Cycle {
    let a = cpu.read_r8(Reg::A);
    cpu.write_r8(Reg::A, !a);
    cpu.set_flag(Flag::N, true);
    cpu.set_flag(Flag::H, true);
    Cycle::machine(1)
}

fn reti_d9(cpu: &mut Cpu) -> Cycle {
    let addr = cpu.pop();
    cpu.set_pc(addr);
    cpu.set_irq(true);
    Cycle::machine(4)
}

fn di_f3(cpu: &mut Cpu) -> Cycle {
    cpu.set_irq(false);
    Cycle::machine(1)
}

fn ei_fb(cpu: &mut Cpu) -> Cycle {
    cpu.set_irq(true);
    Cycle::machine(1)
}

fn stop_10(_: &mut Cpu) -> Cycle {
    Cycle::machine(1)
}

fn halt_76(cpu: &mut Cpu) -> Cycle {
    cpu.set_halted(true);
    Cycle::machine(1)
}

fn daa_27(cpu: &mut Cpu) -> Cycle {
    let mut a = cpu.read_r8(Reg::A) as i32;

    if cpu.get_flag(Flag::N) {
        if cpu.get_flag(Flag::H) {
            a = (a - 6) & 0xFF;
        }
        if cpu.get_flag(Flag::C) {
            a -= 0x60;
        }
    } else {
        if cpu.get_flag(Flag::H) || (a & 0x0F) > 0x09 {
            a += 0x06;
        }
        if cpu.get_flag(Flag::C) || a > 0x9F {
            a += 0x60;
        }
    }

    if (a & 0x100) == 0x100 {
        cpu.set_flag(Flag::C, true);
    }
    a &= 0xFF;
    cpu.write_r8(Reg::A, a as u8);
    cpu.set_flag(Flag::Z, a == 0);
    cpu.set_flag(Flag::H, false);
    Cycle::machine(1)
}

fn_add!(add_09, r16: Reg16::HL, r16: Reg16::BC, Cycle::machine(2));
fn_add!(add_19, r16: Reg16::HL, r16: Reg16::DE, Cycle::machine(2));
fn_add!(add_29, r16: Reg16::HL, r16: Reg16::HL, Cycle::machine(2));
fn_add!(add_39, r16: Reg16::HL, r16: Reg16::SP, Cycle::machine(2));

fn_add!(add_80, r8: Reg::B, Cycle::machine(1));
fn_add!(add_81, r8: Reg::C, Cycle::machine(1));
fn_add!(add_82, r8: Reg::D, Cycle::machine(1));
fn_add!(add_83, r8: Reg::E, Cycle::machine(1));
fn_add!(add_84, r8: Reg::H, Cycle::machine(1));
fn_add!(add_85, r8: Reg::L, Cycle::machine(1));
fn_add!(add_86, r8: Reg::HL,Cycle::machine(2));
fn_add!(add_87, r8: Reg::A, Cycle::machine(2));
fn_adc!(adc_88, r8: Reg::B, Cycle::machine(1));
fn_adc!(adc_89, r8: Reg::C, Cycle::machine(1));
fn_adc!(adc_8a, r8: Reg::D, Cycle::machine(1));
fn_adc!(adc_8b, r8: Reg::E, Cycle::machine(1));
fn_adc!(adc_8c, r8: Reg::H, Cycle::machine(1));
fn_adc!(adc_8d, r8: Reg::L, Cycle::machine(1));
fn_adc!(adc_8e, r8: Reg::HL,Cycle::machine(2));
fn_adc!(adc_8f, r8: Reg::A, Cycle::machine(1));

fn_sub!(sub_90, r8: Reg::B, Cycle::machine(1));
fn_sub!(sub_91, r8: Reg::C, Cycle::machine(1));
fn_sub!(sub_92, r8: Reg::D, Cycle::machine(1));
fn_sub!(sub_93, r8: Reg::E, Cycle::machine(1));
fn_sub!(sub_94, r8: Reg::H, Cycle::machine(1));
fn_sub!(sub_95, r8: Reg::L, Cycle::machine(1));
fn_sub!(sub_96, r8: Reg::HL,Cycle::machine(2));
fn_sub!(sub_97, r8: Reg::A, Cycle::machine(1));
fn_sbc!(sbc_98, r8: Reg::B, Cycle::machine(1));
fn_sbc!(sbc_99, r8: Reg::C, Cycle::machine(1));
fn_sbc!(sbc_9a, r8: Reg::D, Cycle::machine(1));
fn_sbc!(sbc_9b, r8: Reg::E, Cycle::machine(1));
fn_sbc!(sbc_9c, r8: Reg::H, Cycle::machine(1));
fn_sbc!(sbc_9d, r8: Reg::L, Cycle::machine(1));
fn_sbc!(sbc_9e, r8: Reg::HL,Cycle::machine(1));
fn_sbc!(sbc_9f, r8: Reg::A, Cycle::machine(1));

fn_and!(and_a0, Reg::B, Cycle::machine(1));
fn_and!(and_a1, Reg::C, Cycle::machine(1));
fn_and!(and_a2, Reg::D, Cycle::machine(1));
fn_and!(and_a3, Reg::E, Cycle::machine(1));
fn_and!(and_a4, Reg::H, Cycle::machine(1));
fn_and!(and_a5, Reg::L, Cycle::machine(1));
fn_and!(and_a6, Reg::HL,Cycle::machine(2));
fn_and!(and_a7, Reg::A, Cycle::machine(1));
fn_xor!(xor_a8, Reg::B, Cycle::machine(1));
fn_xor!(xor_a9, Reg::C, Cycle::machine(1));
fn_xor!(xor_aa, Reg::D, Cycle::machine(1));
fn_xor!(xor_ab, Reg::E, Cycle::machine(1));
fn_xor!(xor_ac, Reg::H, Cycle::machine(1));
fn_xor!(xor_ad, Reg::L, Cycle::machine(1));
fn_xor!(xor_ae, Reg::HL,Cycle::machine(2));
fn_xor!(xor_af, Reg::A, Cycle::machine(1));

fn_or!(or_b0, Reg::B, Cycle::machine(1));
fn_or!(or_b1, Reg::C, Cycle::machine(1));
fn_or!(or_b2, Reg::D, Cycle::machine(1));
fn_or!(or_b3, Reg::E, Cycle::machine(1));
fn_or!(or_b4, Reg::H, Cycle::machine(1));
fn_or!(or_b5, Reg::L, Cycle::machine(1));
fn_or!(or_b6, Reg::HL,Cycle::machine(2));
fn_or!(or_b7, Reg::A, Cycle::machine(1));
fn_cp!(cp_b8, Reg::B, Cycle::machine(1));
fn_cp!(cp_b9, Reg::C, Cycle::machine(1));
fn_cp!(cp_ba, Reg::D, Cycle::machine(1));
fn_cp!(cp_bb, Reg::E, Cycle::machine(1));
fn_cp!(cp_bc, Reg::H, Cycle::machine(1));
fn_cp!(cp_bd, Reg::L, Cycle::machine(1));
fn_cp!(cp_be, Reg::HL,Cycle::machine(2));
fn_cp!(cp_bf, Reg::A, Cycle::machine(1));

fn_add!(add_c6, u8, Cycle::machine(2));
fn_sub!(sub_d6, u8, Cycle::machine(2));
fn_and!(and_e6, u8, Cycle::machine(2));
fn_or!(or_f6, u8, Cycle::machine(2));

fn_add!(add_e8, r16: Reg16::SP, i8, Cycle::machine(4));

fn_adc!(adc_ce, u8, Cycle::machine(2));
fn_sbc!(sbc_de, u8, Cycle::machine(2));
fn_xor!(xor_ee, u8, Cycle::machine(2));
fn_cp!(cp_fe, u8, Cycle::machine(2));

fn_ld!(ld_08, (u16), r16: Reg16::SP, Cycle::machine(2));

fn_ld!(ld_f8, r16: Reg16::HL, r16: i8+Reg16::SP, Cycle::machine(3));
fn_ld!(ld_f9, r16: Reg16::SP, r16: Reg16::HL, Cycle::machine(2));
fn_ld!(ld_fa, r8: Reg::A, (u16), Cycle::machine(4));
fn_ld!(ld_ea, (u16), r8: Reg::A, Cycle::machine(4));

fn_ld!(ld_0e, r8: Reg::C, u8, Cycle::machine(2));
fn_ld!(ld_1e, r8: Reg::E, u8, Cycle::machine(2));
fn_ld!(ld_2e, r8: Reg::L, u8, Cycle::machine(2));
fn_ld!(ld_3e, r8: Reg::A, u8, Cycle::machine(2));

fn_ld!(ld_0a, r8: Reg::A, rptr: Reg16::BC, Cycle::machine(2));
fn_ld!(ld_1a, r8: Reg::A, rptr: Reg16::DE, Cycle::machine(2));
fn_ld!(ld_2a, r8: Reg::A, rptr+: Reg16::HL, Cycle::machine(2));
fn_ld!(ld_3a, r8: Reg::A, rptr-: Reg16::HL, Cycle::machine(2));

fn_ld!(ld_e0, (FF00+u8), r8: Reg::A, Cycle::machine(3));
fn_ld!(ld_f0, r8: Reg::A, (FF00+u8), Cycle::machine(3));

fn_ld!(ld_e2, (FF00+Reg::C), r8: Reg::C, Cycle::machine(2));
fn_ld!(ld_f2, r8: Reg::C, (FF00+Reg::C), Cycle::machine(2));

fn_ld!(ld_02, rptr: Reg16::BC, r8: Reg::A, Cycle::machine(2));
fn_ld!(ld_12, rptr: Reg16::DE, r8: Reg::A, Cycle::machine(2));
fn_ld!(ld_22, rptr+: Reg16::HL, r8: Reg::A, Cycle::machine(2));
fn_ld!(ld_32, rptr-: Reg16::HL, r8: Reg::A, Cycle::machine(2));

fn_ld!(ld_01, r16: Reg16::HL, u16, Cycle::machine(3));
fn_ld!(ld_11, r16: Reg16::DE, u16, Cycle::machine(3));
fn_ld!(ld_21, r16: Reg16::HL, u16, Cycle::machine(3));
fn_ld!(ld_31, r16: Reg16::SP, u16, Cycle::machine(3));

fn_ld!(ld_06, r8: Reg::B, u8, Cycle::machine(2));
fn_ld!(ld_16, r8: Reg::D, u8, Cycle::machine(2));
fn_ld!(ld_26, r8: Reg::H, u8, Cycle::machine(2));
fn_ld!(ld_36, r8: Reg::HL, u8, Cycle::machine(2));

fn_ld!(ld_40, r8: Reg::B, r8: Reg::B, Cycle::machine(1));
fn_ld!(ld_50, r8: Reg::D, r8: Reg::B, Cycle::machine(1));
fn_ld!(ld_60, r8: Reg::H, r8: Reg::B, Cycle::machine(1));
fn_ld!(ld_70, r8: Reg::HL, r8: Reg::B, Cycle::machine(2));

fn_ld!(ld_41, r8: Reg::B, r8: Reg::C, Cycle::machine(1));
fn_ld!(ld_51, r8: Reg::D, r8: Reg::C, Cycle::machine(1));
fn_ld!(ld_61, r8: Reg::H, r8: Reg::C, Cycle::machine(1));
fn_ld!(ld_71, r8: Reg::HL,r8:  Reg::C, Cycle::machine(2));

fn_ld!(ld_42, r8: Reg::B, r8: Reg::D, Cycle::machine(1));
fn_ld!(ld_52, r8: Reg::D, r8: Reg::D, Cycle::machine(1));
fn_ld!(ld_62, r8: Reg::H, r8: Reg::D, Cycle::machine(1));
fn_ld!(ld_72, r8: Reg::HL,r8:  Reg::D, Cycle::machine(2));

fn_ld!(ld_43, r8: Reg::B, r8: Reg::E, Cycle::machine(1));
fn_ld!(ld_53, r8: Reg::D, r8: Reg::E, Cycle::machine(1));
fn_ld!(ld_63, r8: Reg::H, r8: Reg::E, Cycle::machine(1));
fn_ld!(ld_73, r8: Reg::HL,r8:  Reg::E, Cycle::machine(2));

fn_ld!(ld_44, r8: Reg::B, r8: Reg::H, Cycle::machine(1));
fn_ld!(ld_54, r8: Reg::D, r8: Reg::H, Cycle::machine(1));
fn_ld!(ld_64, r8: Reg::H, r8: Reg::H, Cycle::machine(1));
fn_ld!(ld_74, r8: Reg::HL,r8:  Reg::H, Cycle::machine(2));

fn_ld!(ld_45, r8: Reg::B, r8: Reg::L, Cycle::machine(1));
fn_ld!(ld_55, r8: Reg::D, r8: Reg::L, Cycle::machine(1));
fn_ld!(ld_65, r8: Reg::H, r8: Reg::L, Cycle::machine(1));
fn_ld!(ld_75, r8: Reg::HL,r8:  Reg::L, Cycle::machine(2));

fn_ld!(ld_46, r8: Reg::B, r8: Reg::HL, Cycle::machine(2));
fn_ld!(ld_56, r8: Reg::D, r8: Reg::HL, Cycle::machine(2));
fn_ld!(ld_66, r8: Reg::H, r8: Reg::HL, Cycle::machine(2));

fn_ld!(ld_47, r8: Reg::B, r8: Reg::A, Cycle::machine(1));
fn_ld!(ld_57, r8: Reg::D, r8: Reg::A, Cycle::machine(1));
fn_ld!(ld_67, r8: Reg::H, r8: Reg::A, Cycle::machine(1));
fn_ld!(ld_77, r8: Reg::HL,r8:  Reg::A, Cycle::machine(2));

fn_ld!(ld_48, r8: Reg::C, r8: Reg::B, Cycle::machine(1));
fn_ld!(ld_58, r8: Reg::E, r8: Reg::B, Cycle::machine(1));
fn_ld!(ld_68, r8: Reg::L, r8: Reg::B, Cycle::machine(1));
fn_ld!(ld_78, r8: Reg::A, r8: Reg::B, Cycle::machine(1));

fn_ld!(ld_49, r8: Reg::C, r8: Reg::C, Cycle::machine(1));
fn_ld!(ld_59, r8: Reg::E, r8: Reg::C, Cycle::machine(1));
fn_ld!(ld_69, r8: Reg::L, r8: Reg::C, Cycle::machine(1));
fn_ld!(ld_79, r8: Reg::A, r8: Reg::C, Cycle::machine(1));

fn_ld!(ld_4a, r8: Reg::C, r8: Reg::D, Cycle::machine(1));
fn_ld!(ld_5a, r8: Reg::E, r8: Reg::D, Cycle::machine(1));
fn_ld!(ld_6a, r8: Reg::L, r8: Reg::D, Cycle::machine(1));
fn_ld!(ld_7a, r8: Reg::A, r8: Reg::D, Cycle::machine(1));

fn_ld!(ld_4b, r8: Reg::C, r8: Reg::E, Cycle::machine(1));
fn_ld!(ld_5b, r8: Reg::E, r8: Reg::E, Cycle::machine(1));
fn_ld!(ld_6b, r8: Reg::L, r8: Reg::E, Cycle::machine(1));
fn_ld!(ld_7b, r8: Reg::A, r8: Reg::E, Cycle::machine(1));

fn_ld!(ld_4c, r8: Reg::C, r8: Reg::H, Cycle::machine(1));
fn_ld!(ld_5c, r8: Reg::E, r8: Reg::H, Cycle::machine(1));
fn_ld!(ld_6c, r8: Reg::L, r8: Reg::H, Cycle::machine(1));
fn_ld!(ld_7c, r8: Reg::A, r8: Reg::H, Cycle::machine(1));

fn_ld!(ld_4d, r8: Reg::C, r8: Reg::L, Cycle::machine(1));
fn_ld!(ld_5d, r8: Reg::E, r8: Reg::L, Cycle::machine(1));
fn_ld!(ld_6d, r8: Reg::L, r8: Reg::L, Cycle::machine(1));
fn_ld!(ld_7d, r8: Reg::A, r8: Reg::L, Cycle::machine(1));

fn_ld!(ld_4e, r8: Reg::C, r8: Reg::HL, Cycle::machine(2));
fn_ld!(ld_5e, r8: Reg::E, r8: Reg::HL, Cycle::machine(2));
fn_ld!(ld_6e, r8: Reg::L, r8: Reg::HL, Cycle::machine(2));
fn_ld!(ld_7e, r8: Reg::A, r8: Reg::HL, Cycle::machine(2));

fn_ld!(ld_4f, r8: Reg::C, r8: Reg::A, Cycle::machine(1));
fn_ld!(ld_5f, r8: Reg::E, r8: Reg::A, Cycle::machine(1));
fn_ld!(ld_6f, r8: Reg::L, r8: Reg::A, Cycle::machine(1));
fn_ld!(ld_7f, r8: Reg::A, r8: Reg::A, Cycle::machine(1));

fn_inc!(inc_03, r16: Reg16::BC, Cycle::machine(2));
fn_inc!(inc_13, r16: Reg16::DE, Cycle::machine(2));
fn_inc!(inc_23, r16: Reg16::HL, Cycle::machine(2));
fn_inc!(inc_33, r16: Reg16::SP, Cycle::machine(2));

fn_inc!(inc_04, r8: Reg::B, Cycle::machine(1));
fn_inc!(inc_14, r8: Reg::D, Cycle::machine(1));
fn_inc!(inc_24, r8: Reg::H, Cycle::machine(1));
fn_inc!(inc_34, r8: Reg::HL, Cycle::machine(3));

fn_dec!(dec_05, r8: Reg::B, Cycle::machine(1));
fn_dec!(dec_15, r8: Reg::D, Cycle::machine(1));
fn_dec!(dec_25, r8: Reg::H, Cycle::machine(1));
fn_dec!(dec_35, r8: Reg::HL, Cycle::machine(3));

fn_dec!(dec_0b, r16: Reg16::BC, Cycle::machine(2));
fn_dec!(dec_1b, r16: Reg16::DE, Cycle::machine(2));
fn_dec!(dec_2b, r16: Reg16::HL, Cycle::machine(2));
fn_dec!(dec_3b, r16: Reg16::SP, Cycle::machine(2));

fn_inc!(inc_0c, r8: Reg::C, Cycle::machine(1));
fn_inc!(inc_1c, r8: Reg::E, Cycle::machine(1));
fn_inc!(inc_2c, r8: Reg::L, Cycle::machine(1));
fn_inc!(inc_3c, r8: Reg::A, Cycle::machine(1));

fn_dec!(dec_0d, r8: Reg::C, Cycle::machine(1));
fn_dec!(dec_1d, r8: Reg::E, Cycle::machine(1));
fn_dec!(dec_2d, r8: Reg::L, Cycle::machine(1));
fn_dec!(dec_3d, r8: Reg::A, Cycle::machine(1));

fn_pop!(pop_c1, Reg16::BC, Cycle::machine(3));
fn_pop!(pop_d1, Reg16::DE, Cycle::machine(3));
fn_pop!(pop_e1, Reg16::HL, Cycle::machine(3));
fn_pop!(pop_f1, Reg16::AF, Cycle::machine(3));

fn_push!(push_c5, Reg16::BC, Cycle::machine(4));
fn_push!(push_d5, Reg16::DE, Cycle::machine(4));
fn_push!(push_e5, Reg16::HL, Cycle::machine(4));
fn_push!(push_f5, Reg16::AF, Cycle::machine(4));

fn_jp!(jp_c2, if not Flag::Z, u16, Cycle::machine(4), Cycle::machine(3));
fn_jp!(jp_c3, u16, Cycle::machine(4));
fn_jp!(jp_d2, if not Flag::C, u16, Cycle::machine(4), Cycle::machine(3));
fn_jp!(jp_ca, if Flag::Z, u16, Cycle::machine(4), Cycle::machine(3));
fn_jp!(jp_da, if Flag::C, u16, Cycle::machine(4), Cycle::machine(3));
fn_jp!(jp_e9, r16: Reg16::HL, Cycle::machine(1));

fn_jr!(jr_20, if not Flag::Z, i8, Cycle::machine(3), Cycle::machine(2));
fn_jr!(jr_30, if not Flag::C, i8, Cycle::machine(3), Cycle::machine(2));
fn_jr!(jr_18, i8, Cycle::machine(3));
fn_jr!(jr_28, if Flag::Z, i8, Cycle::machine(3), Cycle::machine(2));
fn_jr!(jr_38, if Flag::C, i8, Cycle::machine(3), Cycle::machine(2));

fn_call!(call_c4, if not Flag::Z, u16, Cycle::machine(6), Cycle::machine(3));
fn_call!(call_d4, if not Flag::C, u16, Cycle::machine(6), Cycle::machine(3));
fn_call!(call_cc, if Flag::Z, u16, Cycle::machine(6), Cycle::machine(3));
fn_call!(call_dc, if Flag::C, u16, Cycle::machine(6), Cycle::machine(3));
fn_call!(call_cd, u16, Cycle::machine(6));

fn_ret!(ret_c0, if not Flag::Z, Cycle::machine(5), Cycle::machine(2));
fn_ret!(ret_d0, if not Flag::C, Cycle::machine(5), Cycle::machine(2));
fn_ret!(ret_c8, if Flag::Z, Cycle::machine(5), Cycle::machine(2));
fn_ret!(ret_d8, if Flag::C, Cycle::machine(5), Cycle::machine(2));
fn_ret!(ret_c9, Cycle::machine(4));

fn_rst!(rst_c7, 0x0000, Cycle::machine(4));
fn_rst!(rst_cf, 0x0008, Cycle::machine(4));
fn_rst!(rst_d7, 0x0010, Cycle::machine(4));
fn_rst!(rst_df, 0x0018, Cycle::machine(4));
fn_rst!(rst_e7, 0x0020, Cycle::machine(4));
fn_rst!(rst_ef, 0x0028, Cycle::machine(4));
fn_rst!(rst_f7, 0x0030, Cycle::machine(4));
fn_rst!(rst_ff, 0x0038, Cycle::machine(4));

#[macro_use]
mod macros {
    #[macro_export]
    macro_rules! fn_ld {
        ($name:ident, r16: $dst:expr, r16: i8+$src:expr, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                let val = cpu.fetch() as i8 as i16 as u16 + cpu.read_r16($src);
                cpu.write_r16($dst, val);

                $cycle
            }
        };
        ($name:ident, (u16), r8: $src:expr, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                let val = cpu.read_r8($src);
                let addr = cpu.fetch_16();
                cpu.write_ram(addr, val);
                $cycle
            }
        };
        ($name:ident, r8: $src:expr, (u16), $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                let addr = cpu.fetch_16();
                let val = cpu.read_ram(addr);
                cpu.write_r8($src, val);
                $cycle
            }
        };
        ($name:ident, r16: $dst:expr, r16: $src:expr, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                let val = cpu.read_r16($src);
                cpu.write_r16($dst, val);
                $cycle
            }
        };
        ($name:ident, rptr: $dst:expr, r8: $src:expr, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                let val = cpu.read_r8($src);
                let addr = cpu.read_r16($dst);
                cpu.write_ram(addr, val);
                $cycle
            }
        };
        ($name:ident, rptr: $dst:expr, r16: $src:expr, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                let val = cpu.read_r16($src);
                let addr = cpu.read_r16($dst);
                cpu.write_ram(addr, val.low_byte());
                cpu.write_ram(addr + 1, val.high_byte());
                $cycle
            }
        };
        ($name:ident, (u16), r16: $src:expr, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                let val = cpu.read_r16($src);
                let addr = cpu.fetch_16();
                cpu.write_ram(addr, val.low_byte());
                cpu.write_ram(addr + 1, val.high_byte());
                $cycle
            }
        };
        ($name:ident, r8: $dst:expr, rptr: $src:expr, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                let addr = cpu.read_r16($src);
                let val = cpu.read_ram(addr);
                cpu.write_r8($dst, val);
                $cycle
            }
        };
        ($name:ident, r8: $dst:expr, rptr+: $src:expr, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                let addr = cpu.read_r16($src);
                let val = cpu.read_ram(addr);
                cpu.write_r16($src, addr.wrapping_add(1));
                cpu.write_r8($dst, val);
                $cycle
            }
        };
        ($name:ident, r8: $dst:expr, rptr-: $src:expr, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                let addr = cpu.read_r16($src);
                let val = cpu.read_ram(addr);
                cpu.write_r16($src, addr.wrapping_sub(1));
                cpu.write_r8($dst, val);
                $cycle
            }
        };
        ($name:ident, rptr+: $dst:expr, r16: $src:expr, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                let val = cpu.read_r16($src);
                let addr = cpu.read_r16($dst);
                cpu.write_ram(addr, val.low_byte());
                cpu.write_ram(addr + 1, val.high_byte());
                cpu.write_r16($dst, addr.wrapping_add(1));
                $cycle
            }
        };
        ($name:ident, rptr-: $dst:expr, r16: $src:expr, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                let val = cpu.read_r16($src);
                let addr = cpu.read_r16($dst);
                cpu.write_ram(addr, val.low_byte());
                cpu.write_ram(addr + 1, val.high_byte());
                cpu.write_r16($dst, addr.wrapping_sub(1));
                $cycle
            }
        };
        ($name:ident, rptr-: $dst:expr, r8: $src:expr, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                let val = cpu.read_r8($src);
                let addr = cpu.read_r16($dst);
                cpu.write_ram(addr, val);
                cpu.write_r16($dst, addr.wrapping_sub(1));
                $cycle
            }
        };
        ($name:ident, rptr+: $dst:expr, r8: $src:expr, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                let val = cpu.read_r8($src);
                let addr = cpu.read_r16($dst);
                cpu.write_ram(addr, val);
                cpu.write_r16($dst, addr.wrapping_add(1));
                $cycle
            }
        };
        ($name:ident, r16: $dst:expr, u16, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                let val = cpu.fetch_16();
                cpu.write_r16($dst, val);
                $cycle
            }
        };
        ($name:ident, r8: $dst:expr, u8, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                let val = cpu.fetch();
                cpu.write_r8($dst, val);
                $cycle
            }
        };
        ($name:ident, (FF00+u8), r8: $src:expr, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                let val = cpu.read_r8($src);
                let addr = cpu.fetch() as u16 + 0xFF;
                cpu.write_ram(addr, val);
                $cycle
            }
        };
        ($name:ident, r8: $dst:expr, (FF00+u8), $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                let addr = cpu.fetch() as u16 + 0xFF00;
                let val = cpu.read_ram(addr);
                cpu.write_r8($dst, val);
                $cycle
            }
        };
        ($name:ident, (FF00+$dst:expr), r8: $src:expr, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                let val = cpu.read_r8($src);
                let addr = cpu.read_r8($dst) as u16 + 0xFF00;
                cpu.write_ram(addr, val);
                $cycle
            }
        };
        ($name:ident, r8: $dst:expr, (FF00+$src:expr), $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                let addr = cpu.read_r8($src) as u16 + 0xFF00;
                let val = cpu.read_ram(addr);
                cpu.write_r8($dst, val);
                $cycle
            }
        };
        ($name:ident, r8: $dst:expr, r8: $src:expr, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                let val = cpu.read_r8($src);
                cpu.write_r8($dst, val);
                $cycle
            }
        };
    }

    #[macro_export]
    macro_rules! fn_and {
        ($name:ident, u8, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                let val = cpu.fetch();
                cpu.and_a_u8(val);
                $cycle
            }
        };
        ($name:ident, $reg:expr, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                let val = cpu.read_r8($reg);
                cpu.and_a_u8(val);
                $cycle
            }
        };
    }

    #[macro_export]
    macro_rules! fn_xor {
        ($name:ident, u8, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                let val = cpu.fetch();
                cpu.xor_a_u8(val);
                $cycle
            }
        };
        ($name:ident, $reg:expr, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                let val = cpu.read_r8($reg);
                cpu.xor_a_u8(val);
                $cycle
            }
        };
    }

    #[macro_export]
    macro_rules! fn_or {
        ($name:ident, u8, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                let val = cpu.fetch();
                cpu.or_a_u8(val);
                $cycle
            }
        };
        ($name:ident, $reg:expr, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                let val = cpu.read_r8($reg);
                cpu.or_a_u8(val);
                $cycle
            }
        };
    }

    #[macro_export]
    macro_rules! fn_add {
        ($name:ident, r16: $a:expr, r16: $b:expr, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                cpu.add_r16($a, $b);
                $cycle
            }
        };
        ($name:ident, u8, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                let val = cpu.fetch();
                cpu.add_a_u8(val, false);
                $cycle
            }
        };
        ($name:ident, r8: $src:expr, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                let val = cpu.read_r8($src);
                cpu.add_a_u8(val, false);
                $cycle
            }
        };
        ($name:ident, r16: $dst:expr, i8, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                let val = cpu.fetch() as i8 as i16 as u16;
                let dst_v = cpu.read_r16($dst);
                let res = dst_v.wrapping_add(val);
                let set_c = dst_v.low_byte().check_c_carry(val.low_byte());
                let set_h = dst_v.low_byte().check_h_carry(val.low_byte());

                cpu.write_r16($dst, res);
                cpu.set_flag(Flag::Z, false);
                cpu.set_flag(Flag::N, false);
                cpu.set_flag(Flag::H, set_h);
                cpu.set_flag(Flag::C, set_c);
                $cycle
            }
        };
    }

    #[macro_export]
    macro_rules! fn_adc {
        ($name:ident, r8: $src:expr, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                let val = cpu.read_r8($src);
                cpu.add_a_u8(val, true);
                $cycle
            }
        };
        ($name:ident, u8, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                let val = cpu.fetch();
                cpu.add_a_u8(val, true);
                $cycle
            }
        };
    }

    #[macro_export]
    macro_rules! fn_sub {
        ($name:ident, r16: $a:expr, r16: $b:expr, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                cpu.sub_r16($a, $b);
                $cycle
            }
        };
        ($name:ident, r8: $src:expr, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                let val = cpu.read_r8($src);
                cpu.sub_a_u8(val, false);
                $cycle
            }
        };
        ($name:ident, u8, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                let val = cpu.fetch();
                cpu.sub_a_u8(val, false);
                $cycle
            }
        };
    }

    #[macro_export]
    macro_rules! fn_sbc {
        ($name:ident, u8, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                let val = cpu.fetch();
                cpu.sub_a_u8(val, true);
                $cycle
            }
        };
        ($name:ident, r8: $src:expr, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                let val = cpu.read_r8($src);
                cpu.sub_a_u8(val, true);
                $cycle
            }
        };
    }

    #[macro_export]
    macro_rules! fn_cp {
        ($name:ident, u8, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                let val = cpu.fetch();
                cpu.cp_a_u8(val);
                $cycle
            }
        };
        ($name:ident, $reg:expr, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                let val = cpu.read_r8($reg);
                cpu.cp_a_u8(val);
                $cycle
            }
        };
    }

    #[macro_export]
    macro_rules! fn_pop {
        ($name:ident, $reg:expr, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                let val = cpu.pop();
                cpu.write_r16($reg, val);
                $cycle
            }
        };
    }

    #[macro_export]
    macro_rules! fn_push {
        ($name:ident, $reg:expr, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                let val = cpu.read_r16($reg);
                cpu.push(val);
                $cycle
            }
        };
    }

    #[macro_export]
    macro_rules! fn_inc {
        ($name:ident, r8: $reg:expr, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                cpu.inc_r8($reg);
                $cycle
            }
        };
        ($name:ident, r16: $reg:expr, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                cpu.inc_r16($reg);
                $cycle
            }
        };
    }

    #[macro_export]
    macro_rules! fn_dec {
        ($name:ident, r8: $reg:expr, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                cpu.dec_r8($reg);
                $cycle
            }
        };

        ($name:ident, r16: $reg:expr, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                cpu.dec_r16($reg);
                $cycle
            }
        };
    }

    #[macro_export]
    macro_rules! fn_jp {
        ($name:ident, if $flag:expr, u16, $cycle_true:expr, $cycle_false:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                let addr = cpu.fetch_16();
                let f = cpu.get_flag($flag);
                if f {
                    cpu.set_pc(addr);
                    $cycle_true
                } else {
                    $cycle_false
                }
            }
        };

        ($name:ident, if not $flag:expr, u16, $cycle_true:expr, $cycle_false:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                let addr = cpu.fetch_16();
                let f = cpu.get_flag($flag);
                if !f {
                    cpu.set_pc(addr);
                    $cycle_true
                } else {
                    $cycle_false
                }
            }
        };

        ($name:ident, r16: $reg:expr, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                let addr = cpu.read_r16($reg);
                cpu.set_pc(addr);
                $cycle
            }
        };

        ($name:ident, u16, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                let addr = cpu.fetch_16();
                cpu.set_pc(addr);
                $cycle
            }
        };
    }

    #[macro_export]
    macro_rules! fn_jr {
        ($name:ident, if $flag:expr, i8, $cycle_true:expr, $cycle_false:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                let offset = cpu.fetch() as i8 as u16;
                let f = cpu.get_flag($flag);
                if f {
                    let new_addr = cpu.get_pc().wrapping_add(offset);
                    cpu.set_pc(new_addr);
                    $cycle_true
                } else {
                    $cycle_false
                }
            }
        };
        ($name:ident, if not $flag:expr, i8, $cycle_true:expr, $cycle_false:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                let offset = cpu.fetch() as i8 as u16;
                let f = cpu.get_flag($flag);
                if !f {
                    let new_addr = cpu.get_pc().wrapping_add(offset);
                    cpu.set_pc(new_addr);
                    $cycle_true
                } else {
                    $cycle_false
                }
            }
        };

        ($name:ident, i8, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                let offset = cpu.fetch() as i8 as u16;
                let new_addr = cpu.get_pc().wrapping_add(offset);
                cpu.set_pc(new_addr);
                $cycle
            }
        };
    }
    #[macro_export]
    macro_rules! fn_call {
        ($name:ident, if $flag:expr, u16, $cycle_true:expr, $cycle_false:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                let addr = cpu.fetch_16();
                let f = cpu.get_flag($flag);
                if f {
                    cpu.push(cpu.get_pc());

                    cpu.set_pc(addr);

                    $cycle_true
                } else {
                    $cycle_false
                }
            }
        };
        ($name:ident, if not $flag:expr, u16, $cycle_true:expr, $cycle_false:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                let addr = cpu.fetch_16();
                let f = cpu.get_flag($flag);
                if !f {
                    cpu.push(cpu.get_pc());

                    cpu.set_pc(addr);

                    $cycle_true
                } else {
                    $cycle_false
                }
            }
        };
        ($name:ident, u16, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                let addr = cpu.fetch_16();
                cpu.push(cpu.get_pc());

                cpu.set_pc(addr);

                $cycle
            }
        };
    }

    #[macro_export]
    macro_rules! fn_ret {
        ($name:ident, if $flag:expr, $cycle_true:expr, $cycle_false:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                // TODO: Do we pop even if the condition is not met anyway?
                let addr = cpu.pop();
                let f = cpu.get_flag($flag);
                if f {
                    cpu.set_pc(addr);
                    $cycle_true
                } else {
                    $cycle_false
                }
            }
        };
        ($name:ident, if not $flag:expr, $cycle_true:expr, $cycle_false:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                // TODO: Do we pop even if the condition is not met anyway?
                let addr = cpu.pop();
                let f = cpu.get_flag($flag);
                if !f {
                    cpu.set_pc(addr);
                    $cycle_true
                } else {
                    $cycle_false
                }
            }
        };
        ($name:ident, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                let addr = cpu.pop();
                cpu.set_pc(addr);

                $cycle
            }
        };
    }

    #[macro_export]
    macro_rules! fn_rst {
        ($name:ident, $addr: expr, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                cpu.push(cpu.get_pc());
                cpu.set_pc($addr);

                $cycle
            }
        };
    }

    #[macro_export]
    macro_rules! fn_impl {
        ($name:ident, $block:block, $cycle:expr) => {
            fn $name(cpu: &mut Cpu) -> Cycle {
                $block

                    $cycle
            }
        }
    }
}
