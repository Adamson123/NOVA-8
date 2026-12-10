use std::{cell::RefCell, rc::Rc, time::Duration};

use crate::programs::demo_program;
use dioxus::prelude::*;
use sap_2_extended::{computer::index::Computer, core::cpu::registers::*};
pub struct Machine {
    pub seq: Signal<usize>,
    pub pc: Signal<u16>,
    pub a: Signal<u8>,
    pub b: Signal<u8>,
    pub c: Signal<u8>,
    pub opcode: Signal<u8>,
}

pub fn use_machine() -> Machine {
    let computer = use_hook(|| Rc::new(RefCell::new(Computer::new())));

    let mut seq = use_signal(|| 0usize);
    let mut pc = use_signal(|| 0u16);
    let mut a = use_signal(|| 0u8);
    let mut b = use_signal(|| 0u8);
    let mut c = use_signal(|| 0u8);
    let mut opcode = use_signal(|| 0u8);

    use_hook(|| {
        let computer = computer.clone();
        computer.borrow_mut().init();

        {
            let mut machine = computer.borrow_mut();
            machine.init();
            machine.load_program(demo_program());
            //  machine.state = State::Running;
        }

        dioxus::prelude::spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_millis(100)).await;
                let (seq_val, a_val, b_val, c_val, pc_val, opcode_val) = {
                    let mut computer = computer.borrow_mut();
                    computer.step();
                    (
                        computer.cpu.sequencer.read(),
                        computer.cpu.registers.a.read(),
                        computer.cpu.registers.b.read(),
                        computer.cpu.registers.c.read(),
                        computer.cpu.registers.pc.read(),
                        computer.cpu.registers.ir.read(),
                    )
                };

                seq.set(seq_val);
                a.set(a_val);
                b.set(b_val);
                c.set(c_val);
                pc.set(pc_val);
                opcode.set(opcode_val);
            }
        });
    });

    Machine {
        seq,
        pc,
        a,
        b,
        c,
        opcode,
    }
}
