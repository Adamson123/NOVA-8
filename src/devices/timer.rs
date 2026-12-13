use crate::devices::Device;

#[derive(Debug)]
pub struct TimerState {
    pub count: u8,
    pub target: u8,
    pub irq_sent: bool,
    // pub h_index: u8,
    pub enabled: bool,
}

pub struct Timer {
    pub device: Device<TimerState>,
}

impl Timer {
    pub fn new() -> Self {
        Timer {
            device: Device::new(TimerState {
                count: 0,
                target: 0,
                irq_sent: false,
                enabled: false,
                //  h_index,
            }),
        }
    }

    pub fn start(&mut self) {
        self.device.start(|state, device_comms| {
            let acknowledge = || {
                let _ = device_comms.acknowledge_send.send(());
            };

            if let Ok(in_port) = device_comms.input_port_recv.try_recv() {
                acknowledge();
                //Enable/Disable Timer
                if in_port == 0x1 {
                    let data = device_comms.data_recv.recv().unwrap();
                    state.enabled = data > 0;
                    return;
                }

                //Set target value
                if in_port == 0x2 {
                    let data = device_comms.data_recv.recv().unwrap();
                    println!("Input port 2 requested, receiving target: {}", data);
                    state.target = data;
                    state.irq_sent = false;
                    state.count = 0;
                    return;
                }
            }

            if let Ok(out_port) = device_comms.output_port_recv.try_recv() {
                acknowledge();
                //Output enable/disable state
                if out_port == 0x1 {
                    println!(
                        "Output port 1 requested, sending enabled state: {}",
                        state.enabled
                    );
                    let _ = device_comms.data_send.send(state.enabled as u8);
                }

                //Output target value
                if out_port == 0x2 {
                    println!("Output port 1 requested, sending target: {}", state.target);
                    let _ = device_comms.data_send.send(state.target);
                }
            }

            if !state.enabled {
                return;
            }

            if state.count < state.target {
                state.count += 1;
            }

            if state.count == state.target && !state.irq_sent {
                println!("Interrupt!!! {}", state.target);
                let _ = device_comms.irq_send.send(());
                state.irq_sent = true;
            }
        });
    }
}

#[test]
fn interrupt_comm_test() {
    let mut timer = Timer::new();
    timer.start();

    //enable
    timer.device.input_data(0x1, 1);

    if let Ok(irq) = timer.device.computer_comms.irq_recv.recv() {
        let _ = timer.device.stop();
        assert_eq!(irq, ());
    }
}

#[test]
fn target_input_port_test() {
    let mut timer = Timer::new();
    timer.start();

    //enable
    timer.device.input_data(0x1, 1);
    //set target
    timer.device.input_data(0x2, 24);

    if let Ok(_) = timer.device.computer_comms.irq_recv.recv() {
        let end_state = timer.device.stop();
        if let Some(state) = end_state {
            assert_eq!(state.target, 24);
        }
    }
}

#[test]
fn target_output_port_test() {
    let mut timer = Timer::new();
    timer.start();

    //enable
    timer.device.input_data(0x1, 1);
    //set target
    timer.device.input_data(0x2, 25);

    let _ = timer.device.computer_comms.output_port_send.send(0x2);
    if let Ok(data) = timer.device.computer_comms.data_recv.recv() {
        assert_eq!(data, 25)
    }
}
