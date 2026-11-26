use dioxus::prelude::*;

//mod components;
//mod core;

//use components::PrimaryButton;
//use core::cpu::CPU;

use sap_2_lab::core::cpu::CPU;
use sap_2_lab::core::opcodes::{get_opcode_as_u8, Opcodes};
use std::{cell::RefCell, rc::Rc, time::Duration};

const FAVICON: Asset = asset!("/assets/favicon.ico");
const MAIN_CSS: Asset = asset!("/assets/main.css");
//const HEADER_SVG: Asset = asset!("/assets/header.svg");
const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

mod js {
    pub mod console {
        use dioxus::document;

        pub fn log_usize(data: usize) {
            document::eval(&format!("console.log({});", data));
        }

        pub fn log_isize(data: isize) {
            document::eval(&format!("console.log({});", data));
        }

        pub fn log_str(data: &str) {
            document::eval(&format!("console.log('{}');", data));
        }

        pub fn log_string(data: String) {
            document::eval(&format!("console.log('{}');", data));
        }
    }
}

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let cpu = use_hook(|| Rc::new(RefCell::new(CPU::new())));

    let mut seq = use_signal(|| 0usize);

    let mut pc = use_signal(|| 0u16);
    let mut a_register = use_signal(|| 0u8);
    let mut b_register = use_signal(|| 0u8);
    let mut c_register = use_signal(|| 0u8);
    let mut opcode = use_signal(|| 0u8);

    // spawn exactly once, on mount
    use_hook(|| {
        let cpu = cpu.clone();
        js::console::log_string(
            cpu.borrow()
                .cu
                .get_formatted_micro_instructions(get_opcode_as_u8(&Opcodes::LDAA))
                .unwrap_or_else(|| "No micro-instructions found for opcode 1".to_string()),
        );

        cpu.borrow_mut().init();
        dioxus::prelude::spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_millis(100)).await;
                let (seq_val, a_val, b_val, c_val, pc_val, opcode_val) = {
                    let mut c = cpu.borrow_mut();
                    c.step();
                    (
                        c.sequencer.read(),
                        c.registers.a.read(),
                        c.registers.b.read(),
                        c.registers.c.read(),
                        c.registers.pc.read(),
                        c.registers.ir.read(),
                    )
                };

                seq.set(seq_val);
                a_register.set(a_val);
                b_register.set(b_val);
                c_register.set(c_val);
                pc.set(pc_val);
                opcode.set(opcode_val);

                // document::eval(&format!(
                //     "console.log('Opcode:{}, SEQ:{}, PC:{}, A:{}, B:{}, C:{}');",
                //     opcode_val, seq_val, pc_val, a_val, b_val, c_val
                // ));
            }
        });
    });

    rsx! {
        document::Link { rel: "icon", href: FAVICON }
           document::Link { rel: "stylesheet", href: MAIN_CSS }
        document::Link { rel: "stylesheet", href: TAILWIND_CSS }

        h1 { class: "text-4xl text-pink-500", "SAP-2 Lab" }

         p {
         class: "text-purple-500",  "Program Counter : {pc}"
         }

        p {
         class: "text-yellow-500",  "Sequencer : {seq}"
         }
        p {
         class: "text-green-500",  "Opcode : {opcode}"
         }

         p {
         class: "text-green-500",  "Register A : {a_register}"
         }

            p {
            class: "text-blue-500",  "Register B : {b_register}"
            }

            p {
            class: "text-red-500",  "Register C : {c_register}"
            }


        Hero {}
    }
}

#[component]
pub fn Hero() -> Element {
    rsx! {
        h1 { class: "text-4xl text-pink-500", "Biggest TEXT" }
    }
}
