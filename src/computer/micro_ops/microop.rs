#[derive(Debug, Clone, Copy)]
pub enum MicroOp {
    // ==========================================
    // Register Transfer Operations
    // ==========================================
    // Program Counter (PC)
    PcOut,
    PcIn,
    PcInc,
    PclIn,
    PchIn,
    PclOut,
    PchOut,

    // Memory Address Register (MAR)
    MarIn,
    MarlIn,
    MarhIn,

    // Memory Data Register (MDR)
    MdrIn,
    MdrOut,

    // Instruction Register (IR)
    IrIn,

    // General Registers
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

    // ==========================================
    // Memory Operations
    // ==========================================
    RamIn,
    RamOut,

    // ==========================================
    // ALU Operations
    // ==========================================
    // Arithmetic
    AluAdd,
    AluSub,
    AluMul,
    AluIMul,
    AluDiv,
    AluIDiv,
    AluInc,
    AluDec,

    // Bitwise
    AluAnd,
    AluOr,
    AluXor,
    AluNot,

    // Comparison
    AluCmp,

    // ==========================================
    // Branching Operations
    // ==========================================
    // Zero flag
    PclLoadIfZero,
    PchLoadIfZero,

    // Not-zero flag
    PclLoadIfNotZero,
    PchLoadIfNotZero,

    // Carry flag
    PclLoadIfCarry,
    PchLoadIfCarry,

    // Not-carry flag
    PclLoadIfNotCarry,
    PchLoadIfNotCarry,

    // Signed comparisons
    PclLoadIfLess,
    PchLoadIfLess,

    PclLoadIfGreaterEqual,
    PchLoadIfGreaterEqual,

    PclLoadIfGreater,
    PchLoadIfGreater,

    PclLoadIfLessEqual,
    PchLoadIfLessEqual,

    //Unsigned comparisons
    PclLoadIfBelow,
    PchLoadIfBelow,

    PclLoadIfAboveEqual,
    PchLoadIfAboveEqual,

    PclLoadIfAbove,
    PchLoadIfAbove,

    PclLoadIfBelowEqual,
    PchLoadIfBelowEqual,

    // ==========================================
    // Stack Operations
    // ==========================================
    SpIn,
    SpOut,
    SplIn,
    SplOut,
    SphIn,
    SphOut,
    SpInc,
    SpDec,

    // ==========================================
    // Control Operations
    // ==========================================
    Clr,

    OUTPUT,
    INPUT,

    HALT,
}
