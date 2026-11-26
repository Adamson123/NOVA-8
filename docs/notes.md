// Reactive state. Writing to it re-renders this component with the new text.
let mut text = use_signal(|| String::from("A text"));

    let mut create_file = move || {
        // Function to create a file
        let path = "output.txt";
        let content = "This is the content of the file.";
        std::fs::write(path, content).expect("Unable to write file");
        send_notification_to_omarchy("SAP-2-Lab", "File created successfully!");
        text.set(String::from("File created successfully!"));
    };

    fn send_notification_to_omarchy(title: &str, body: &str) {
        // `--` so a title starting with "-" isn't parsed as a flag
        match std::process::Command::new("notify-send")
            .arg("--")
            .arg(title)
            .arg(body)
            .status()
        {
            Ok(status) if status.success() => {
                report("Notification sent");
            }
            Ok(status) => report(&format!("notify-send exited with {status}")),
            Err(error) => report(&format!("Unable to run notify-send: {error}")),
        }
    }

    fn report(message: &str) {
        eprintln!("{message}");
        let escaped = message
            .replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('\n', "\\n");
        let _ = document::eval(&format!("alert(\"{escaped}\")"));
    }
    rsx! {
        div {
            id: "hero",
            img { src: HEADER_SVG, id: "header" }
            div { id: "links",
                a { href: "https://dioxuslabs.com/learn/0.7/", "📚 Learn Dioxus" }
                a { href: "https://dioxuslabs.com/awesome", "🚀 Awesome Dioxus" }
                a { href: "https://github.com/dioxus-community/", "📡 Community Libraries" }
                a { href: "https://github.com/DioxusLabs/sdk", "⚙️ Dioxus Development Kit" }
                a { href: "https://marketplace.visualstudio.com/items?itemName=DioxusLabs.dioxus", "💫 VSCode Extension" }
                a { href: "https://discord.gg/XgGxMSkvUM", "👋 Community Discord" }
            }
        }
        div {
           class: "flex flex-col items-center justify-center gap-2 mt-7",

           div {
            class: "flex flex-col items-center justify-center gap-2",

            onclick: move |_| create_file(),

            span { "{text}" }
            // button { class: "cursor-pointer px-4 py-2 rounded-sm gap-2 bg-blue-500", onclick: move |_| create_file(), "BTN label" }
            PrimaryButton {
                label: "Create File".to_string(),
                onclick: move |_| create_file()
            }
        }
        }
    }









    for _ in 0..3 {
        // //PC -> MAR
        // wbus.write(pc.read());
        // mar.write(wbus.read());
        cpu.pc_out();
        cpu.mar_in();

        // //RAM -> MDR
        // let value = ram.read(mar.read());
        // wbus.write(value as u16);
        // mdr.write(wbus.read() as u8);
        cpu.ram_out();
        cpu.mdr_in();

        // //MDR -> IR
        // wbus.write(mdr.read() as u16);
        // ir.write(wbus.read() as u8);
        cpu.mdr_out();
        cpu.ir_in();

        // //PC++
        // pc.increment();
        cpu.pc_inc();

        println!("IR: {}", cpu.ir.read());
        //  println!("PC: {}", cpu.pc.read());
    }


        // in a component
    // let cpu = Arc::new(RwLock::new(CPU::new())); // not reactive

    // let mut cpu_writer = cpu.write().unwrap();
    // cpu_writer.ram.write(0, 1);

    // let cpu_2 = cpu.clone();

    // dioxus::prelude::spawn(async move {
    //     {
    //         let mut cpu_writer = cpu_2.write().unwrap();
    //         cpu_writer.sequencer.clear();
    //         cpu_writer.fetch();
    //         cpu_writer.state = State::Running;
    //     }

    //     loop {
    //         tokio::time::sleep(std::time::Duration::from_millis(1)).await;

    //         let sequencer = {
    //             let mut cpu_writer = cpu_2.write().unwrap();
    //             cpu_writer.step();
    //             cpu_writer.sequencer.read()
    //         };

    //         //  print!("Sequencer");
    //         js::console::log(sequencer);
    //     }
    // });

    // One CPU + one background loop for this component's lifetime.

    // let mut seq = use_signal(|| 0usize);
    // let cpu = use_hook(|| {
    //     let cpu = Arc::new(RwLock::new(CPU::new()));
    //     {
    //         let mut w = cpu.write().unwrap(); // guard dropped at the closing brace
    //         w.ram.write(0, 1);
    //         w.sequencer.clear();
    //         w.fetch();
    //         w.state = State::Running;
    //     }

    //     let cpu_task = cpu.clone();
    //     dioxus::prelude::spawn(async move {
    //         loop {
    //             tokio::time::sleep(std::time::Duration::from_millis(1)).await;
    //             {
    //                 let mut w = cpu_task.write().unwrap(); // scoped again
    //                 w.step();
    //             }
    //         }
    //     });

    //     cpu
    // });

    // short-lived read: no other guard is alive here
    // let seq = {
    //     let r = cpu.read().unwrap();
    //     r.sequencer.state
    // };

    // Machine state: not reactive, not signal-bearing.
    // let cpu = use_hook(|| Rc::new(RefCell::new(CPU::new())));

    // // What the UI shows. Reactive.
    // let mut seq = use_signal(|| 0usize);

    // use_future(move || {
    //     let cpu = cpu.clone();
    //     async move {
    //         {
    //             let mut c = cpu.borrow_mut();
    //             c.sequencer.clear();
    //             c.fetch();
    //             c.state = State::Running;
    //         } // borrow ends here, before any await

    //         loop {
    //             tokio::time::sleep(std::time::Duration::from_millis(16)).await; // ~60 Hz
    //             let value = {
    //                 let mut c = cpu.borrow_mut();
    //                 for _ in 0..16 {
    //                     c.step();
    //                 }
    //                 c.sequencer.read()
    //             }; // borrow dropped
    //             seq.set(value); // signal write happens outside the borrow
    //         }
    //     }
    // });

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
