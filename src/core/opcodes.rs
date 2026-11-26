pub enum Opcodes {
    NOP = 0,  //1 byte
    LDA = 1,  //2 bytes
    LDB = 2,  //2 bytes
    LDC = 3,  //2 bytes
    LDT = 4,  //2 bytes
    JMP = 5,  //3 bytes
    LDAA = 6, //3 bytes
    LDBA = 7, //3 bytes
    LDCA = 8, //3 bytes
    LDTB = 9, //3 bytes
}

pub fn get_opcode_as_u8(opcode: &Opcodes) -> u8 {
    match opcode {
        Opcodes::NOP => 0,
        Opcodes::LDA => 1,
        Opcodes::LDB => 2,
        Opcodes::LDC => 3,
        Opcodes::LDT => 4,
        Opcodes::JMP => 5,
        Opcodes::LDAA => 6,
        Opcodes::LDBA => 7,
        Opcodes::LDCA => 8,
        Opcodes::LDTB => 9,
    }
}
