use dioxus::prelude::*;

use crate::state::use_machine;

const FAVICON: Asset = asset!("/assets/favicon.ico");
const MAIN_CSS: Asset = asset!("/assets/main.css");
const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

#[component]
pub fn App() -> Element {
    let machine_signal = use_machine();
    let machine = machine_signal.read();

    rsx! {
        document::Link { rel: "icon", href: FAVICON }
        document::Link { rel: "stylesheet", href: MAIN_CSS }
        document::Link { rel: "stylesheet", href: TAILWIND_CSS }

        h1 { class: "text-4xl text-pink-500", "SAP-2 Extended" }

        p { class: "text-purple-500", "Program Counter : {machine.pc}" }
        p { class: "text-yellow-500", "Sequencer : {machine.seq}" }
        p { class: "text-green-500", "Opcodes : {machine.opcode}" }
        p { class: "text-green-500", "Register A : {machine.a}" }
        p { class: "text-blue-500", "Register B : {machine.b}" }
        p { class: "text-red-500", "Register C : {machine.c}" }
    }
}
