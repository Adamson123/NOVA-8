use std::{
    sync::mpsc,
    thread::{self, JoinHandle},
    time::Duration,
};

pub struct ComputerComms {
    pub irq_recv: mpsc::Receiver<u8>,
    pub output_port_send: mpsc::Sender<u8>,
    pub data_recv: mpsc::Receiver<u8>,
    pub input_port_send: mpsc::Sender<u8>,
    pub data_send: mpsc::Sender<u8>,
    pub data_recieved_recv: mpsc::Receiver<()>,
    pub stop_device_send: mpsc::Sender<()>,
}

pub struct DeviceComms {
    pub irq_send: mpsc::Sender<u8>,
    pub output_port_recv: mpsc::Receiver<u8>,
    pub data_send: mpsc::Sender<u8>,
    pub input_port_recv: mpsc::Receiver<u8>,
    pub data_recv: mpsc::Receiver<u8>,
    pub data_recieved_send: mpsc::Sender<()>,
    pub stop_device_recv: mpsc::Receiver<()>,
}

#[derive(Debug)]
pub struct TimerState {
    pub count: u8,
    pub target: u8,
    pub irq_sent: bool,
    pub h_index: u8,
    pub enabled: bool,
}

pub struct Timer {
    pub computer_comms: ComputerComms,
    state: Option<TimerState>,
    device_comms: Option<DeviceComms>,
    started: bool,
    thread: Option<JoinHandle<TimerState>>,
}
impl Timer {
    pub fn new(h_index: u8) -> Self {
        let (irq_send, irq_recv) = mpsc::channel::<u8>();
        let (stop_device_send, stop_device_recv) = mpsc::channel::<()>();
        let (output_port_send, output_port_recv) = mpsc::channel::<u8>();
        let (input_port_send, input_port_recv) = mpsc::channel::<u8>();
        let (data_send, data_recv) = mpsc::channel::<u8>();
        let (dev_data_send, com_data_recv) = mpsc::channel::<u8>();
        let (data_recieved_send, data_recieved_recv) = mpsc::channel::<()>();

        Timer {
            state: Some(TimerState {
                count: 0,
                target: 0,
                irq_sent: false,
                enabled: false,
                h_index,
            }),
            device_comms: Some(DeviceComms {
                irq_send,
                stop_device_recv,
                output_port_recv,
                input_port_recv,
                data_recv,
                data_send: dev_data_send,
                data_recieved_send,
            }),
            computer_comms: ComputerComms {
                irq_recv,
                stop_device_send,
                output_port_send,
                input_port_send,
                data_send,
                data_recv: com_data_recv,
                data_recieved_recv,
            },
            thread: None,
            started: false,
        }
    }

    pub fn start(&mut self) {
        if self.started {
            return;
        }

        if self.state.is_none() || self.device_comms.is_none() {
            panic!("Timer state or device communications not initialized");
        }

        let mut state = self.state.take().unwrap();
        let device_comms = self.device_comms.take().unwrap();

        self.thread = Some(std::thread::spawn(move || {
            loop {
                match device_comms
                    .stop_device_recv
                    .recv_timeout(Duration::from_millis(100))
                {
                    Ok(()) | Err(mpsc::RecvTimeoutError::Disconnected) => break,
                    Err(mpsc::RecvTimeoutError::Timeout) => {}
                }

                if let Ok(in_port) = device_comms.input_port_recv.try_recv() {
                    //Enable/Disable Timer
                    if in_port == 0x1 {
                        let data = device_comms.data_recv.recv().unwrap();
                        state.enabled = data > 0;
                        let _ = device_comms.data_recieved_send.send(());
                        continue;
                    }

                    //Set target value
                    if in_port == 0x2 {
                        let data = device_comms.data_recv.recv().unwrap();
                        println!("Input port 2 requested, receiving target: {}", data);
                        state.target = data;
                        state.irq_sent = false;
                        state.count = 0;
                        let _ = device_comms.data_recieved_send.send(());
                        continue;
                    }
                }

                if let Ok(out_port) = device_comms.output_port_recv.try_recv() {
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
                    continue;
                }

                if state.count < state.target {
                    state.count += 1;
                }

                if state.count == state.target && !state.irq_sent {
                    println!("Interrupt!!! {}", state.target);
                    let _ = device_comms.irq_send.send(state.h_index);
                    state.irq_sent = true;
                }
            }

            state
        }));

        self.started = true;
    }

    pub fn stop(&mut self) -> Option<TimerState> {
        if self.thread.is_some() {
            let _ = self.computer_comms.stop_device_send.send(());
            return Some(self.thread.take().unwrap().join().unwrap());
        }
        None
    }

    // pub fn enable(&self) {
    //     let _ = self.computer_comms.input_port_send.send(0x1);
    //     let _ = self.computer_comms.data_send.send(1);
    //     thread::sleep(Duration::from_millis(1000));
    // }

    // pub fn disable(&self) {
    //     let _ = self.computer_comms.input_port_send.send(0x1);
    //     let _ = self.computer_comms.data_send.send(0);
    // }

    pub fn input_data(&self, port: u8, data: u8) {
        let _ = self.computer_comms.input_port_send.send(port);
        let _ = self.computer_comms.data_send.send(data);
    }

    pub fn input_data_blocking(&self, port: u8, data: u8) {
        let _ = self.computer_comms.input_port_send.send(port);
        let _ = self.computer_comms.data_send.send(data);

        let _ = self.computer_comms.data_recieved_recv.recv();
    }
}

#[test]
fn interrupt_comm_test() {
    let mut timer = Timer::new(1);
    timer.start();

    //enable
    timer.input_data(0x1, 1);

    if let Ok(irq) = timer.computer_comms.irq_recv.recv() {
        let _ = timer.stop();
        assert_eq!(irq, 1);
    }
}

#[test]
fn target_input_port_test() {
    let mut timer = Timer::new(1);
    timer.start();

    //enable
    timer.input_data(0x1, 1);
    //set target
    timer.input_data(0x2, 24);

    if let Ok(_) = timer.computer_comms.irq_recv.recv() {
        let end_state = timer.stop();
        if let Some(state) = end_state {
            assert_eq!(state.target, 24);
        }
    }
}

#[test]
fn target_output_port_test() {
    let mut timer = Timer::new(1);
    timer.start();

    //enable
    timer.input_data(0x1, 1);
    //set target
    timer.input_data(0x2, 25);

    let _ = timer.computer_comms.output_port_send.send(0x2);
    if let Ok(data) = timer.computer_comms.data_recv.recv() {
        assert_eq!(data, 25)
    }
}
