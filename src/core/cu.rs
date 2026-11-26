use std::collections::HashMap;

use crate::core::{microop::MicroOp, microprogram};

pub struct CU {
    microprogram: HashMap<u8, Vec<Vec<MicroOp>>>,
}

impl CU {
    pub fn new() -> Self {
        CU {
            microprogram: microprogram::build(),
        }
    }

    pub fn register_microprogram(&mut self, opcode: u8, micro_ops: Vec<Vec<MicroOp>>) {
        self.microprogram.insert(opcode, micro_ops);
    }

    pub fn generate_signal(&self, opcode: &u8, t: &usize) -> Option<Vec<MicroOp>> {
        self.microprogram
            .get(opcode)
            .and_then(|steps| steps.get(*t))
            .cloned()
    }

    pub fn get_formatted_micro_instructions(&self, opcode: u8) -> Option<String> {
        self.microprogram.get(&opcode).map(|instructions| {
            instructions
                .iter()
                .map(|micro_ops| {
                    let ops: Vec<String> = micro_ops.iter().map(|op| format!("{:?}", op)).collect();
                    format!("[{}]", ops.join(", "))
                })
                .collect::<Vec<_>>()
                .join(" ")
        })
    }
}
