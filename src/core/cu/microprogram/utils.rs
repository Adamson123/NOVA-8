use crate::core::cpu::MicroOp::{self, self::*};

pub fn fetch_sequence() -> Vec<Vec<MicroOp>> {
    vec![
        vec![PcOut, MarIn],
        vec![RamOut, MdrIn],
        vec![MdrOut, IrIn, PcInc],
    ]
}

pub fn read_ram_sequence() -> Vec<Vec<MicroOp>> {
    vec![vec![PcOut, MarIn], vec![RamOut, MdrIn, PcInc]]
}

pub fn read_ram_sequence_no_inc() -> Vec<Vec<MicroOp>> {
    vec![vec![PcOut, MarIn], vec![RamOut, MdrIn]]
}

pub fn clr_sequence() -> Vec<Vec<MicroOp>> {
    vec![vec![Clr]]
}

pub fn load_addr_into_mar_sequence() -> Vec<Vec<MicroOp>> {
    fetch_sequence()
        .into_iter()
        .chain(read_ram_sequence())
        .chain(vec![vec![MdrOut, TmpIn]])
        .chain(read_ram_sequence())
        .chain(vec![vec![TmpOut, MarlIn], vec![MdrOut, MarhIn]])
        .collect()
}
