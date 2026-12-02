use sap_2_extended::core::{
    cu::{
        get_opcode_as_u8,
        Opcodes::{self, *},
    },
    memory_interface::index::from_ram_base_address,
};

pub fn demo_program() -> Vec<(u16, u8)> {
    let [high, low] = from_ram_base_address(1105).to_be_bytes();
    let [high2, low2] = from_ram_base_address(21).to_be_bytes();
    let [high3, low3] = from_ram_base_address(0).to_be_bytes();

    vec![
        (0, get_opcode_as_u8(LDA)),
        (1, 235),
        (2, get_opcode_as_u8(LDB)),
        (3, 4),
        (4, get_opcode_as_u8(LDC)),
        (5, 13),
        (6, get_opcode_as_u8(LDA)),
        (7, 25),
        (8, get_opcode_as_u8(JMP)),
        (9, low2),   // low
        (10, high2), // high
        (20, 111),   // data
        (21, get_opcode_as_u8(LDAA)),
        (22, low),  // low
        (23, high), // high
        (24, get_opcode_as_u8(ADD)),
        (25, get_opcode_as_u8(JMP)),
        (26, low3),  // low
        (27, high3), // high
        (1105, 172),
    ]
}
