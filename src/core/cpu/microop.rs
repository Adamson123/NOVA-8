#[derive(Debug, Clone, Copy)]
pub enum MicroOp {
    PcOut,
    PcIn,
    PcInc,
    PclIn,
    PchIn,
    PclOut,
    PchOut,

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

    TrIn,
    TrOut,
    TrlIn,
    TrhIn,
    TrlOut,
    TrhOut,

    RamIn,
    RamOut,

    AluAdd,
    AluSub,
    AluMul,
    AluDiv,

    AluInc,
    AluDec,

    AluAnd,
    AluOr,
    AluXor,
    AluNot,

    AluCmp,

    PclLoadIfZero,
    PchLoadIfZero,
    PclLoadIfNotZero,
    PchLoadIfNotZero,

    PclLoadIfCarry,
    PchLoadIfCarry,
    PclLoadIfNotCarry,
    PchLoadIfNotCarry,

    // SpIn,
    // SpOut,
    SplIn,
    SplOut,
    SphIn,
    SphOut,
    SpInc,
    SpDec,

    Clr,
}
