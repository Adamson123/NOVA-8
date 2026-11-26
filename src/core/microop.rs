use crate::core::cpu::CPU;

#[derive(Debug, Clone, Copy)]
pub enum MicroOp {
    PcOut,
    PcIn,
    PcInc,
    PclIn,
    PchIn,

    MarIn,
    MarlIn,
    MarhIn,

    MdrIn,
    MdrOut,

    IrIn,

    AIn,
    AOut,

    BIn,
    BOut,

    CIn,
    COut,

    TmpIn,
    TmpOut,

    RamIn,
    RamOut,

    Clr,
}
