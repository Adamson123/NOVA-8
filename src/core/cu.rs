use std::collections::HashMap;

//use dioxus::document;

use crate::core::{
    microop::MicroOp::{self, *},
    opcodes::*,
};

pub struct CU {
    microprogram: HashMap<u8, Vec<Vec<MicroOp>>>,
}

impl CU {
    pub fn new() -> Self {
        let mut microprogram = HashMap::new();

        //Opcode NOP
        microprogram.insert(
            get_opcode_as_u8(&Opcodes::NOP),
            CU::fetch_sequence()
                .into_iter()
                .chain(CU::clr_sequence())
                .collect(),
        );

        //Opcode LDA, total 4 micro-operations, fetch + read ram + load A
        microprogram.insert(
            get_opcode_as_u8(&Opcodes::LDA),
            CU::fetch_sequence()
                .into_iter()
                .chain(CU::read_ram_sequence())
                .chain(vec![vec![MdrOut, AIn]])
                .chain(CU::clr_sequence())
                .collect(),
        );

        //Opcode LDB
        microprogram.insert(
            get_opcode_as_u8(&Opcodes::LDB),
            CU::fetch_sequence()
                .into_iter()
                .chain(CU::read_ram_sequence())
                .chain(vec![vec![MdrOut, BIn]])
                .chain(CU::clr_sequence())
                .collect(),
        );

        //Opcode LDC
        microprogram.insert(
            get_opcode_as_u8(&Opcodes::LDC),
            CU::fetch_sequence()
                .into_iter()
                .chain(CU::read_ram_sequence())
                .chain(vec![vec![MdrOut, CIn]])
                .chain(CU::clr_sequence())
                .collect(),
        );

        //Opcode LDT
        microprogram.insert(
            get_opcode_as_u8(&Opcodes::LDT),
            CU::fetch_sequence()
                .into_iter()
                .chain(CU::read_ram_sequence())
                .chain(vec![vec![MdrOut, TmpIn]])
                .chain(CU::clr_sequence())
                .collect(),
        );

        //Opcode JMP
        microprogram.insert(
            get_opcode_as_u8(&Opcodes::JMP),
            CU::fetch_sequence() //0
                .into_iter()
                .chain(CU::read_ram_sequence()) //1
                .chain(vec![vec![MdrOut, TmpIn]])
                .chain(CU::read_ram_sequence()) /* Pc used here after Pcl is loaded, wrong */  //2
                .chain(vec![vec![TmpOut, PclIn], vec![MdrOut, PchIn]])
                .chain(CU::clr_sequence())
                .collect(),
        );

        //Opcode LDAA
        microprogram.insert(
            get_opcode_as_u8(&Opcodes::LDAA),
            CU::fetch_sequence() //1
                .into_iter()
                .chain(CU::read_ram_sequence()) //2
                .chain(vec![vec![MdrOut, TmpIn]])
                .chain(CU::read_ram_sequence()) /* Pc used here after Pcl is loaded, wrong */  //2
                .chain(vec![vec![TmpOut, MarlIn], vec![MdrOut, MarhIn]])
                .chain(vec![vec![RamOut, MdrIn]]) //3
                .chain(vec![vec![MdrOut, AIn]])
                .chain(CU::clr_sequence())
                .collect(),
        );

        CU { microprogram }
    }

    pub fn register_microprogram(&mut self, opcode: u8, micro_ops: Vec<Vec<MicroOp>>) {
        self.microprogram.insert(opcode, micro_ops);
    }

    pub fn generate_signal(&self, opcode: &u8, t: &usize) -> Option<Vec<MicroOp>> {
        let instructions = self.microprogram.get(opcode);

        if let Some(ins) = instructions {
            let opcode = ins.get(*t);

            let r = if let Some(o) = opcode {
                Some(o.clone())
            } else {
                None
            };
            r
        } else {
            None
        }
    }
}

impl CU {
    //Predifined fetch sequence
    pub fn fetch_sequence() -> Vec<Vec<MicroOp>> {
        vec![
            vec![PcOut, MarIn],
            vec![RamOut, MdrIn],
            vec![MdrOut, IrIn, PcInc],
        ]
    }

    //Predifined ram read sequence
    pub fn read_ram_sequence() -> Vec<Vec<MicroOp>> {
        vec![vec![PcOut, MarIn], vec![RamOut, MdrIn, PcInc]]
    }

    //Predifined ram read sequence - no inc
    pub fn read_ram_sequence_no_inc() -> Vec<Vec<MicroOp>> {
        vec![vec![PcOut, MarIn], vec![RamOut, MdrIn]]
    }

    //Predifined ram read sequence from mar - no inc
    //  pub fn read_ram_sequence_no_inc() -> Vec<Vec<MicroOp>> {

    // }

    //Predifined clr sequence
    pub fn clr_sequence() -> Vec<Vec<MicroOp>> {
        vec![vec![Clr]]
    }

    // //Log the micro-instructions of an opcode
    // pub fn log_micro_instructions(&self, opcode: u8) {
    //     if let Some(instructions) = self.microprogram.get(&opcode) {
    //         for (t, micro_ops) in instructions.iter().enumerate() {
    //             let ops: Vec<String> = micro_ops.iter().map(|op| format!("{:?}", op)).collect();
    //             let ops_str = ops.join(", ");
    //             document::eval(&format!("console.log('[{}]');", ops_str));
    //         }
    //     } else {
    //         document::eval(&format!(
    //             "console.log('No micro-instructions found for opcode: {}');",
    //             opcode
    //         ));
    //     }
    // }

    //Get micro instructions of an opcode in [signal,signal][signal,signal] string format
    pub fn get_formatted_micro_instructions(&self, opcode: u8) -> Option<String> {
        if let Some(instructions) = self.microprogram.get(&opcode) {
            let formatted_instructions: Vec<String> = instructions
                .iter()
                .map(|micro_ops| {
                    let ops: Vec<String> = micro_ops.iter().map(|op| format!("{:?}", op)).collect();
                    format!("[{}]", ops.join(", "))
                })
                .collect();
            Some(formatted_instructions.join(" "))
        } else {
            None
        }
    }
}
