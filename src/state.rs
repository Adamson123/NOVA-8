use std::{sync::mpsc, thread, time::Duration};

use crate::programs::demo_program;
use dioxus::prelude::*;
use sap_2_extended::{computer::index::Computer, core::cpu::registers::*};
pub struct Machine {
    pub seq: usize,
    pub pc: u16,
    pub a: u8,
    pub b: u8,
    pub c: u8,
    pub opcode: u8,
}

pub fn use_machine() -> Signal<Machine> {
    let mut machine = use_signal(|| Machine {
        seq: 0,
        pc: 0,
        a: 0,
        b: 0,
        c: 0,
        opcode: 0,
    });

    let (machine_send, machine_recieve) = mpsc::sync_channel::<Machine>(100);

    use_hook(|| {
        std::thread::spawn(move || {
            let mut computer = Computer::new();
            computer.init();
            computer.load_program(demo_program());

            loop {
                thread::sleep(Duration::from_millis(10));

                computer.step();
                let _ = machine_send.send(Machine {
                    seq: computer.cpu.sequencer.read(),
                    a: computer.cpu.registers.a.read(),
                    b: computer.cpu.registers.b.read(),
                    c: computer.cpu.registers.c.read(),
                    pc: computer.cpu.registers.pc.read(),
                    opcode: computer.cpu.registers.ir.read(),
                });
            }
        });

        dioxus::prelude::spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_millis(50)).await;
                for _ in 0..5 {
                    if let Ok(m) = machine_recieve.try_recv() {
                        machine.set(m);
                    } else {
                        break;
                    }
                }
            }
        });
    });

    machine
}
