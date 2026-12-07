use sap_2_extended::core::{
    cpu::{State, CPU},
    cu::{
        get_opcode_as_u8,
        Opcodes::{self, *},
    },
    memory_interface::index::{from_ram_base_address, MemoryBaseAddress},
    registers::*,
};

fn load(program: &[u8]) -> CPU {
    let mut cpu = CPU::new();
    for (i, byte) in program.iter().enumerate() {
        cpu.memory.ram.write(i as u16, *byte);
        /*
        cpu.memory
           .ram
           .write(i as u16 + MemoryBaseAddress::RAM as u16, *byte);
        */
    }
    cpu.init();
    cpu
}

#[test]
fn lda_loads_immediate_operand() {
    let mut cpu = load(&[Opcodes::LDA as u8, 0xEB]);
    // println!("Pointer Before: {}", cpu.registers.pc.read());
    // println!("Pointer Data from RAM: {}", cpu.memory.ram.read(0));
    // println!(
    //     "Pointer Data from MEM: {}",
    //     cpu.memory.read(cpu.registers.pc.read())
    // );
    for _ in 0..7 {
        cpu.step();
    }
    //    println!("Pointer After: {}", cpu.registers.pc.read());
    assert_eq!(cpu.registers.a.read(), 0xEB);
}

#[test]
fn jmp_loads_16_bit_target() {
    let mut cpu = load(&[Opcodes::JMP as u8, 0x34, 0x12]);
    for _ in 0..11 {
        cpu.step();
    }
    assert_eq!(cpu.registers.pc.read(), 0x1234);
}

#[test]
fn ldaa_loads_through_16_bit_pointer() {
    let [high, low] = from_ram_base_address(30).to_be_bytes();

    let mut cpu = load(&[Opcodes::LDAA as u8, low, high]);
    cpu.memory.write(from_ram_base_address(30), 0x5A);

    for _ in 0..13 {
        cpu.step();
    }
    assert_eq!(cpu.registers.a.read(), 0x5A);
}

#[test]
fn ldba_loads_through_16_bit_pointer() {
    let [high, low] = from_ram_base_address(0x20).to_be_bytes();

    let mut cpu = load(&[Opcodes::LDBA as u8, low, high]);
    cpu.memory.write(from_ram_base_address(0x0020), 0x5A);

    for _ in 0..13 {
        cpu.step();
    }

    assert_eq!(cpu.registers.b.read(), 0x5A);
}

#[test]
fn ldca_loads_through_16_bit_pointer() {
    let [high, low] = (MemoryBaseAddress::RAM as u16 + 0x20).to_be_bytes();
    let mut cpu = load(&[Opcodes::LDCA as u8, low, high]);
    cpu.memory.write(from_ram_base_address(0x0020), 0x5A);
    for _ in 0..13 {
        cpu.step();
    }
    assert_eq!(cpu.registers.c.read(), 0x5A);
}

#[test]
fn ldta_loads_through_16_bit_pointer() {
    let [high, low] = from_ram_base_address(0x20).to_be_bytes();
    let mut cpu = load(&[Opcodes::LDTA as u8, low, high]);
    cpu.memory.write(from_ram_base_address(0x0020), 0x5A);
    for _ in 0..13 {
        cpu.step();
    }
    assert_eq!(cpu.registers.tmp.read(), 0x5A);
}

#[test]
fn staa_stores_through_16_bit_pointer() {
    let [high, low] = from_ram_base_address(10).to_be_bytes();
    let mut cpu = load(&[Opcodes::STAA as u8, low, high]);
    cpu.registers.a.write(132);

    for _ in 0..13 {
        cpu.step();
    }

    assert_eq!(cpu.registers.a.read(), cpu.memory.ram.read(10))
}

#[test]
fn stba_stores_through_16_bit_pointer() {
    let [high, low] = from_ram_base_address(10).to_be_bytes();
    let mut cpu = load(&[Opcodes::STBA as u8, low, high]);
    cpu.registers.b.write(132);

    for _ in 0..13 {
        cpu.step();
    }
    assert_eq!(cpu.registers.b.read(), cpu.memory.ram.read(10))
}

#[test]
fn stca_stores_through_16_bit_pointer() {
    let [high, low] = from_ram_base_address(10).to_be_bytes();
    let mut cpu = load(&[Opcodes::STCA as u8, low, high]);
    cpu.registers.c.write(132);
    for _ in 0..13 {
        cpu.step();
    }
    assert_eq!(cpu.registers.c.read(), cpu.memory.ram.read(10))
}

#[test]
fn stta_stores_through_16_bit_pointer() {
    let [high, low] = from_ram_base_address(10).to_be_bytes();
    let mut cpu = load(&[Opcodes::STTA as u8, low, high]);

    cpu.load_program(vec![(0, Opcodes::LDT as u8), (1, 132)]);
    cpu.load_program(vec![(2, Opcodes::STTA as u8), (3, low), (4, high)]);

    // cpu.registers.tmp.write(132);

    for _ in 0..45 {
        cpu.step();
    }
    //Log T value
    println!("T value: {}", cpu.registers.tmp.read());
    assert_eq!(132, cpu.memory.ram.read(10))
}

#[test]
fn ldt_loads_immediate_operand() {
    let mut cpu = load(&[Opcodes::LDT as u8, 0xEB]);
    for _ in 0..7 {
        cpu.step();
    }
    assert_eq!(cpu.registers.tmp.read(), 0xEB);
}

#[test]
fn add_adds_a_and_b() {
    let mut cpu = load(&[get_opcode_as_u8(ADD)]);
    cpu.registers.a.write(5);
    cpu.registers.b.write(7);

    for _ in 0..7 {
        cpu.step();
    }
    assert_eq!(cpu.registers.a.read(), 12);
    assert_eq!(cpu.registers.carry.read(), false);

    // Carry flag test
    // let mut cpu = load(&[get_opcode_as_u8(&ADD)]);

    cpu.init();

    cpu.registers.a.write(u8::MAX);
    cpu.registers.b.write(1);

    println!(
        " A: {}, B: {}",
        cpu.registers.a.read(),
        cpu.registers.b.read(),
    );
    for _ in 0..7 {
        cpu.step();
    }

    println!("Carry flag: {}", cpu.registers.carry.read());

    //    assert_eq!(cpu.registers.a.read(), 194);
    assert_eq!(cpu.registers.carry.read(), true);
}

#[test]
fn sub_subtracts_b_from_a() {
    let mut cpu = load(&[get_opcode_as_u8(SUB)]);
    cpu.registers.a.write(12);
    cpu.registers.b.write(5);

    for _ in 0..7 {
        cpu.step();
    }
    assert_eq!(cpu.registers.a.read(), 7);
}

#[test]
fn inc_increments_a() {
    let mut cpu = load(&[get_opcode_as_u8(INC)]);
    cpu.registers.a.write(12);

    for _ in 0..7 {
        cpu.step();
    }
    assert_eq!(cpu.registers.a.read(), 13);
}
#[test]
fn dec_decrements_a() {
    let mut cpu = load(&[get_opcode_as_u8(DEC)]);
    cpu.registers.a.write(12);

    for _ in 0..7 {
        cpu.step();
    }
    assert_eq!(cpu.registers.a.read(), 11);
}

#[test]
fn and_performs_bitwise_and_on_a_and_b() {
    let mut cpu = load(&[get_opcode_as_u8(AND)]);
    cpu.registers.a.write(0b11001100);
    cpu.registers.b.write(0b10101010);

    for _ in 0..7 {
        cpu.step();
    }
    assert_eq!(cpu.registers.a.read(), 0b10001000);
}

#[test]
fn cmp_sets_zero_flag_if_a_equals_b() {
    let mut cpu = load(&[get_opcode_as_u8(CMP)]);
    cpu.registers.a.write(42);
    cpu.registers.b.write(42);

    for _ in 0..7 {
        cpu.step();
    }
    assert_eq!(cpu.registers.zero.read(), true);
}

#[test]
fn jz_jumps_to_target_if_zero_flag_is_set() {
    let mut cpu = load(&[get_opcode_as_u8(JZ), 0x34, 0x12]);
    cpu.registers.zero.write(true);

    for _ in 0..11 {
        cpu.step();
    }
    assert_eq!(cpu.registers.pc.read(), 0x1234);
}

#[test]
fn jnz_jumps_to_target_if_zero_flag_is_not_set() {
    let mut cpu = load(&[get_opcode_as_u8(JNZ), 0x34, 0x12]);
    cpu.registers.zero.write(false);

    for _ in 0..11 {
        cpu.step();
    }
    assert_eq!(cpu.registers.pc.read(), 0x1234);
}

#[test]
fn jc_jumps_to_target_if_carry_flag_is_set() {
    let mut cpu = load(&[get_opcode_as_u8(JC), 0x34, 0x12]);
    cpu.registers.carry.write(true);

    for _ in 0..11 {
        cpu.step();
    }
    assert_eq!(cpu.registers.pc.read(), 0x1234);
}

#[test]
fn jnc_jumps_to_target_if_carry_flag_is_not_set() {
    let mut cpu = load(&[get_opcode_as_u8(JNC), 0x34, 0x12]);
    cpu.registers.carry.write(false);

    for _ in 0..11 {
        cpu.step();
    }
    assert_eq!(cpu.registers.pc.read(), 0x1234);
}

#[test]
fn push_adds_a_to_stack() {
    let mut cpu = load(&[get_opcode_as_u8(PUSH)]);
    cpu.registers.a.write(0xAC);

    for _ in 0..13 {
        cpu.step();
    }

    let sp = cpu.registers.sp.read();
    assert_eq!(cpu.memory.read(sp), 0xAC);
}

#[test]
fn pop_removes_a_from_stack() {
    let mut cpu = load(&[get_opcode_as_u8(POP)]);
    cpu.registers.sp.write(MemoryBaseAddress::VRAM as u16 - 2);
    cpu.memory.write(cpu.registers.sp.read(), 0xAC);

    for _ in 0..13 {
        cpu.step();
    }

    assert_eq!(cpu.registers.a.read(), 0xAC);
}

#[test]
fn call_calls_a_function() {
    let mut cpu = load(&[get_opcode_as_u8(CALL), 0x34, 0x12]);

    //(19-21)
    for _ in 0..19 {
        cpu.step();
    }

    //Only correct if loop end range from (19-21), if it get pass 21, then the test will fail because pc will be modified by the next instruction
    assert_eq!(cpu.registers.pc.read(), 0x1234);
}

#[test]
fn call_pushes_return_address_to_stack() {
    let mut cpu = load(&[get_opcode_as_u8(CALL), 0x34, 0x12]);

    println!("SP BEFORE CALL: {}", cpu.registers.sp.read());
    let return_address = cpu.registers.pc.read() + 3; // The return address is the address of the instruction after the CALL instruction
    for _ in 0..19 {
        cpu.step();
    }

    println!("SP AFTER CALL: {}", cpu.registers.sp.read());

    let sp = cpu.registers.sp.read();

    println!("RETURN ADDRESS LOW in hex: 0x{:02X}", cpu.memory.read(sp));
    println!(
        "RETURN ADDRESS HIGH as hex: 0x{:02X}",
        cpu.memory.read(sp + 1)
    );
    println!("Actual RETURN ADDRESS: 0x{:04X}", return_address);

    let [high, low] = return_address.to_be_bytes();
    assert_eq!(cpu.memory.read(sp), low);
    assert_eq!(cpu.memory.read(sp + 1), high);
}

#[test]
fn ret_returns_from_a_function() {
    let mut cpu = load(&[get_opcode_as_u8(RET)]);
    cpu.registers.sp.write(MemoryBaseAddress::VRAM as u16 - 2);
    cpu.memory.write(cpu.registers.sp.read(), 0x34);
    cpu.memory.write(cpu.registers.sp.read() + 1, 0x12);

    //(8-12)
    for _ in 0..8 {
        cpu.step();
    }

    // The return address is the address of the instruction after the CALL instruction
    assert_eq!(cpu.registers.pc.read(), 0x1234);
}

#[test]
fn init_resets_cpu_state() {
    let mut cpu = CPU::new();
    cpu.registers.a.write(0xAA);
    cpu.sequencer.increment();
    cpu.state = State::Stopped;

    cpu.init();

    assert_eq!(cpu.registers.a.read(), 0);
    assert_eq!(cpu.sequencer.read(), 0);
    assert!(matches!(cpu.state, State::Running));
}
