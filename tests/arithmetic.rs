mod common;

use common::{assert_flags, load, run};
use nova_8::core::cu::{get_opcode_as_u8, Opcodes};

#[test]
fn add_adds_a_and_b() {
    let mut computer = load(&[get_opcode_as_u8(Opcodes::ADD)]);
    computer.cpu.registers.a.write(5);
    computer.cpu.registers.b.write(7);

    run(&mut computer, 7);

    assert_eq!(computer.cpu.registers.a.read(), 12);
    assert_flags(&computer, false, false, false, false);
}

#[test]
fn add_sets_carry_on_overflow() {
    let mut computer = load(&[get_opcode_as_u8(Opcodes::ADD)]);
    computer.cpu.registers.a.write(u8::MAX);
    computer.cpu.registers.b.write(1);

    run(&mut computer, 7);

    assert_eq!(computer.cpu.registers.a.read(), 0);
    assert_flags(&computer, true, false, true, false);
}

#[test]
fn add_sets_overflow_on_signed_wrap() {
    let mut computer = load(&[get_opcode_as_u8(Opcodes::ADD)]);
    computer.cpu.registers.a.write(0x7F);
    computer.cpu.registers.b.write(1);

    run(&mut computer, 7);

    assert_eq!(computer.cpu.registers.a.read(), 0x80);
    assert_flags(&computer, false, true, false, true);
}

#[test]
fn sub_subtracts_b_from_a() {
    let mut computer = load(&[get_opcode_as_u8(Opcodes::SUB)]);
    computer.cpu.registers.a.write(12);
    computer.cpu.registers.b.write(5);

    run(&mut computer, 7);

    assert_eq!(computer.cpu.registers.a.read(), 7);
    assert_flags(&computer, false, false, false, false);
}

#[test]
fn sub_sets_borrow_and_sign() {
    let mut computer = load(&[get_opcode_as_u8(Opcodes::SUB)]);
    computer.cpu.registers.a.write(5);
    computer.cpu.registers.b.write(12);

    run(&mut computer, 7);

    assert_eq!(computer.cpu.registers.a.read(), 0xF9);
    assert_flags(&computer, false, true, true, false);
}

#[test]
fn sub_sets_overflow_on_signed_wrap() {
    let mut computer = load(&[get_opcode_as_u8(Opcodes::SUB)]);
    computer.cpu.registers.a.write(0x80);
    computer.cpu.registers.b.write(1);

    run(&mut computer, 7);

    assert_eq!(computer.cpu.registers.a.read(), 0x7F);
    assert_flags(&computer, false, false, false, true);
}

#[test]
fn inc_increments_a() {
    let mut computer = load(&[get_opcode_as_u8(Opcodes::INC)]);
    computer.cpu.registers.a.write(12);

    run(&mut computer, 7);

    assert_eq!(computer.cpu.registers.a.read(), 13);
    assert_flags(&computer, false, false, false, false);
}

#[test]
fn inc_sets_overflow_on_signed_wrap() {
    let mut computer = load(&[get_opcode_as_u8(Opcodes::INC)]);
    computer.cpu.registers.a.write(0x7F);

    run(&mut computer, 7);

    assert_eq!(computer.cpu.registers.a.read(), 0x80);
    assert_flags(&computer, false, true, false, true);
}

#[test]
fn inc_sets_carry_on_unsigned_wrap() {
    let mut computer = load(&[get_opcode_as_u8(Opcodes::INC)]);
    computer.cpu.registers.a.write(0xFF);

    run(&mut computer, 7);

    assert_eq!(computer.cpu.registers.a.read(), 0);
    assert_flags(&computer, true, false, true, false);
}

#[test]
fn dec_decrements_a() {
    let mut computer = load(&[get_opcode_as_u8(Opcodes::DEC)]);
    computer.cpu.registers.a.write(12);

    run(&mut computer, 7);

    assert_eq!(computer.cpu.registers.a.read(), 11);
    assert_flags(&computer, false, false, false, false);
}

#[test]
fn dec_sets_overflow_on_signed_wrap() {
    let mut computer = load(&[get_opcode_as_u8(Opcodes::DEC)]);
    computer.cpu.registers.a.write(0x80);

    run(&mut computer, 7);

    assert_eq!(computer.cpu.registers.a.read(), 0x7F);
    assert_flags(&computer, false, false, false, true);
}

#[test]
fn dec_sets_borrow_on_unsigned_wrap() {
    let mut computer = load(&[get_opcode_as_u8(Opcodes::DEC)]);
    computer.cpu.registers.a.write(0);

    run(&mut computer, 7);

    assert_eq!(computer.cpu.registers.a.read(), 0xFF);
    assert_flags(&computer, false, true, true, false);
}

#[test]
fn mul_multiplies_a_and_b() {
    let mut computer = load(&[get_opcode_as_u8(Opcodes::MUL)]);
    computer.cpu.registers.a.write(100);
    computer.cpu.registers.b.write(7);

    run(&mut computer, 7);

    assert_eq!(
        u16::from_be_bytes([
            computer.cpu.registers.b.read(),
            computer.cpu.registers.a.read(),
        ]),
        100 * 7
    );
    // 700 = 0x02BC: A = 0xBC (sign set), B = 0x02, carry set, no signed overflow.
    assert_flags(&computer, false, true, true, false);
}

#[test]
fn mul_sets_zero_flag_when_product_is_zero() {
    let mut computer = load(&[get_opcode_as_u8(Opcodes::MUL)]);
    computer.cpu.registers.a.write(0);
    computer.cpu.registers.b.write(7);

    run(&mut computer, 7);

    assert_eq!(computer.cpu.registers.a.read(), 0);
    assert_eq!(computer.cpu.registers.b.read(), 0);
    assert_flags(&computer, true, false, false, false);
}

#[test]
fn mul_fits_in_one_byte() {
    let mut computer = load(&[get_opcode_as_u8(Opcodes::MUL)]);
    computer.cpu.registers.a.write(15);
    computer.cpu.registers.b.write(7);

    run(&mut computer, 7);

    assert_eq!(computer.cpu.registers.a.read(), 105);
    assert_eq!(computer.cpu.registers.b.read(), 0);
    assert_flags(&computer, false, false, false, false);
}

#[test]
fn imul_multiplies_a_and_b() {
    let mut computer = load(&[get_opcode_as_u8(Opcodes::IMUL)]);
    let a = -100;
    computer.cpu.registers.a.write(a as u8);
    computer.cpu.registers.b.write(7);

    run(&mut computer, 7);

    assert_eq!(
        i16::from_be_bytes([
            computer.cpu.registers.b.read(),
            computer.cpu.registers.a.read(),
        ]),
        -100 * 7
    );
    // -700 = 0xFD44: A = 0x44, B = 0xFD; product doesn't fit in i8.
    assert_flags(&computer, false, false, false, true);
}

#[test]
fn imul_fits_in_signed_byte() {
    let mut computer = load(&[get_opcode_as_u8(Opcodes::IMUL)]);
    computer.cpu.registers.a.write(10);
    computer.cpu.registers.b.write(7);

    run(&mut computer, 7);

    assert_eq!(
        i16::from_be_bytes([
            computer.cpu.registers.b.read(),
            computer.cpu.registers.a.read(),
        ]),
        70
    );
    assert_flags(&computer, false, false, false, false);
}

#[test]
fn imul_negative_result_fits_in_signed_byte() {
    let mut computer = load(&[get_opcode_as_u8(Opcodes::IMUL)]);
    computer.cpu.registers.a.write((-8i8) as u8);
    computer.cpu.registers.b.write(7);

    run(&mut computer, 7);

    assert_eq!(
        i16::from_be_bytes([
            computer.cpu.registers.b.read(),
            computer.cpu.registers.a.read(),
        ]),
        -56
    );
    assert_flags(&computer, false, true, false, false);
}

#[test]
fn div_divides_a_by_b() {
    let mut computer = load(&[get_opcode_as_u8(Opcodes::DIV)]);
    computer.cpu.registers.a.write(100);
    computer.cpu.registers.b.write(7);

    run(&mut computer, 7);

    assert_eq!(computer.cpu.registers.a.read(), 100 / 7);
    assert_eq!(computer.cpu.registers.b.read(), 100 % 7);
    assert_flags(&computer, false, false, false, false);
}

#[test]
fn div_sets_zero_flag_for_zero_quotient() {
    let mut computer = load(&[get_opcode_as_u8(Opcodes::DIV)]);
    computer.cpu.registers.a.write(3);
    computer.cpu.registers.b.write(5);

    run(&mut computer, 7);

    assert_eq!(computer.cpu.registers.a.read(), 0);
    assert_eq!(computer.cpu.registers.b.read(), 3);
    assert_flags(&computer, true, false, false, false);
}

#[test]
fn div_sets_overflow_on_divide_by_zero() {
    let mut computer = load(&[get_opcode_as_u8(Opcodes::DIV)]);
    computer.cpu.registers.a.write(100);
    computer.cpu.registers.b.write(0);

    run(&mut computer, 7);

    assert_eq!(computer.cpu.registers.a.read(), 100);
    assert_eq!(computer.cpu.registers.b.read(), 0);
    assert_flags(&computer, false, false, false, true);
}

#[test]
fn idiv_divides_a_by_b() {
    let mut computer = load(&[get_opcode_as_u8(Opcodes::IDIV)]);
    let a = -100;
    computer.cpu.registers.a.write(a as u8);
    computer.cpu.registers.b.write(7);

    run(&mut computer, 7);

    assert_eq!(computer.cpu.registers.a.read(), (-100 / 7) as u8);
    assert_eq!(computer.cpu.registers.b.read(), (-100 % 7) as u8);
    assert_flags(&computer, false, true, false, false);
}

#[test]
fn idiv_sets_overflow_on_signed_division_overflow() {
    let mut computer = load(&[get_opcode_as_u8(Opcodes::IDIV)]);
    computer.cpu.registers.a.write(0x80); // -128
    computer.cpu.registers.b.write(0xFF); // -1

    run(&mut computer, 7);

    assert_eq!(computer.cpu.registers.a.read(), 0x80);
    assert_flags(&computer, false, true, false, true);
}

#[test]
fn idiv_sets_overflow_on_divide_by_zero() {
    let mut computer = load(&[get_opcode_as_u8(Opcodes::IDIV)]);
    computer.cpu.registers.a.write((-100i8) as u8);
    computer.cpu.registers.b.write(0);

    run(&mut computer, 7);

    assert_eq!(computer.cpu.registers.a.read(), (-100i8) as u8);
    assert_eq!(computer.cpu.registers.b.read(), 0);
    assert_flags(&computer, false, true, false, true);
}
