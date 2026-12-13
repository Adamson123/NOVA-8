use std::collections::HashMap;

use crate::{computer::MicroOp, core::cu::*};

/// Builds the opcode -> microsteps table.
pub fn build() -> HashMap<u8, Vec<Vec<MicroOp>>> {
    let mut microprogram = HashMap::new();

    microprogram.extend(load_immediate_microprogram::build_load_immediate_microprogram());
    microprogram.extend(control_microprogram::build_control_microprogram());
    microprogram.extend(load_from_memory_microprogram::build_load_from_memory_microprogram());
    microprogram.extend(control_flow_microprogram::build_control_flow_microprogram());
    microprogram.extend(store_to_memory::build_store_to_memory_microprogram());
    microprogram.extend(arithmetic_microprogram::build_arithmetic_microprogram());
    microprogram.extend(bitwise_microprogram::build_bitwise_microprogram());
    microprogram.extend(comparison_microprogram::build_comparison_microprogram());
    microprogram
        .extend(conditional_branching_microprogram::build_conditional_branching_microprogram());
    microprogram.extend(stack_microprogram::build_stack_microprogram());
    microprogram.extend(function_call_microprogram::build_function_call_microprogram());
    microprogram.extend(io_microprogram::build_io_microprogram());

    microprogram
}
