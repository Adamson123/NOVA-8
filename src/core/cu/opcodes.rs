#[repr(u8)]
pub enum Opcodes {
    // Control
    NOP = 0, // 1 byte

    // Arithmetic
    ADD = 14, // 1 byte
    SUB = 15, // 1 byte
    MUL = 16, // 1 byte
    DIV = 17, // 1 byte

    // Increment / decrement
    INC = 18, // 1 byte
    DEC = 19, // 1 byte

    // Bitwise operations
    AND = 20, // 1 byte
    OR = 21,  // 1 byte
    XOR = 22, // 1 byte
    NOT = 23, // 1 byte

    // Comparisons
    CMP = 24, // 1 byte

    // Stack
    PUSH = 31, // 1 byte
    POP = 32,  // 1 byte

    // CPU control
    HLT = 33, // 1 byte

    // Load immediate (8-bit)
    LDA = 1, // 2 bytes
    LDB = 2, // 2 bytes
    LDC = 3, // 2 bytes
    LDT = 4, // 2 bytes

    // Control flow
    JMP = 5, // 3 bytes

    // Load from memory (16-bit address)
    LDAA = 6, // 3 bytes
    LDBA = 7, // 3 bytes
    LDCA = 8, // 3 bytes
    LDTA = 9, // 3 bytes

    // Store to memory (16-bit address)
    STAA = 10, // 3 bytes
    STBA = 11, // 3 bytes
    STCA = 12, // 3 bytes
    STTA = 13, // 3 bytes

    // Conditional branching
    //JE = 25,  // 3 bytes
    //JNE = 26, // 3 bytes
    JC = 27,  // 3 bytes
    JNC = 28, // 3 bytes
    JZ = 29,  // 3 bytes
    JNZ = 30, // 3 bytes

    // Function calls
    CALL = 34, // 3 bytes
    RET = 35,  // 1 byte

    //I/O operations
    IN = 36,  // 2 bytes
    OUT = 37, // 2 bytes

    //TODO:
    JLT = 38, // 3 bytes
    JGE = 39, // 3 bytes
    JGT = 40, // 3 bytes
    JLE = 41, // 3 bytes

    JB = 42,  // 3 bytes
    JAE = 43, // 3 bytes
    JA = 44,  // 3 bytes
    JBE = 45, // 3 bytes

    IMUL = 46, // 1 byte
    IDIV = 47, // 1 byte
}

pub fn get_opcode_as_u8(opcode: Opcodes) -> u8 {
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
        Opcodes::LDTA => 9,
        Opcodes::STAA => 10,
        Opcodes::STBA => 11,
        Opcodes::STCA => 12,
        Opcodes::STTA => 13,
        Opcodes::ADD => 14,
        Opcodes::SUB => 15,
        Opcodes::MUL => 16,
        Opcodes::DIV => 17,
        Opcodes::INC => 18,
        Opcodes::DEC => 19,
        Opcodes::AND => 20,
        Opcodes::OR => 21,
        Opcodes::XOR => 22,
        Opcodes::NOT => 23,
        Opcodes::CMP => 24,
        // Opcodes::JE => 25,
        // Opcodes::JNE => 26,
        Opcodes::JC => 27,
        Opcodes::JNC => 28,
        Opcodes::JZ => 29,
        Opcodes::JNZ => 30,
        Opcodes::PUSH => 31,
        Opcodes::POP => 32,
        Opcodes::HLT => 33,
        Opcodes::CALL => 34,
        Opcodes::RET => 35,
        Opcodes::IN => 36,
        Opcodes::OUT => 37,
        //TODO:
        Opcodes::JLT => 38,
        Opcodes::JGE => 39,
        Opcodes::JGT => 40,
        Opcodes::JLE => 41,
        Opcodes::JAE => 42,
        Opcodes::JA => 43,
        Opcodes::JBE => 44,
        Opcodes::JB => 45,
        Opcodes::IMUL => 46,
        Opcodes::IDIV => 47,
    }
}
