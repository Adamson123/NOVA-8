use sap_2_lab::core::{
    cpu::CPU,
    opcodes::{get_opcode_as_u8, Opcodes},
};

/// The demo program that used to live inside `CPU::init`.
pub fn load_demo(cpu: &mut CPU) {
    let program = [
        (0u16, get_opcode_as_u8(&Opcodes::LDA)),
        (1, 235),
        (2, get_opcode_as_u8(&Opcodes::LDB)),
        (3, 124),
        (4, get_opcode_as_u8(&Opcodes::LDC)),
        (5, 13),
        (6, get_opcode_as_u8(&Opcodes::LDA)),
        (7, 25),
        (8, get_opcode_as_u8(&Opcodes::JMP)),
        (9, 21),   // PCL
        (10, 0),   // PCH
        (20, 111), // data
        (21, get_opcode_as_u8(&Opcodes::LDAA)),
        (22, 0b01010001), // PCL
        (23, 0b100),      // PCH
        (24, get_opcode_as_u8(&Opcodes::JMP)),
        (25, 0), // PCL
        (26, 0), // PCH
        (1105, 172),
    ];

    for (addr, byte) in program {
        cpu.ram.write(addr, byte);
    }
}
