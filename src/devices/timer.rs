use std::{sync::mpsc, time::Duration};

pub struct ComputerComms {
    pub irq_recv: mpsc::Receiver<u8>,
    pub output_port_send: mpsc::Sender<u8>,
    pub input_port_send: mpsc::Sender<u8>,
    pub data_send: mpsc::Sender<u8>,
    pub stop_device_send: mpsc::Sender<()>,
}

pub struct DeviceComms {
    pub irq_send: mpsc::Sender<u8>,
    pub output_port_recv: mpsc::Receiver<u8>,
    pub input_port_recv: mpsc::Receiver<u8>,
    pub data_recv: mpsc::Receiver<u8>,
    pub stop_device_recv: mpsc::Receiver<()>,
}

//#[derive(Default)]
pub struct TimerState {
    pub count: u8,
    pub target: u8,
    pub irq_sent: bool,
    pub h_index: u8,
}

// impl Default for TimerState {
//     fn default() -> Self {
//         TimerState {
//             count: 0,
//             target: 0,
//             irq_sent: false,
//             h_index: 0,
//         }
//     }
// }

pub struct Timer {
    pub state: Option<TimerState>,
    pub device_comms: Option<DeviceComms>,
    pub device_handle: ComputerComms,
}
impl Timer {
    pub fn new(h_index: u8) -> Self {
        let (irq_send, irq_recv) = mpsc::channel::<u8>();
        let (stop_device_send, stop_device_recv) = mpsc::channel::<()>();
        let (output_port_send, output_port_recv) = mpsc::channel::<u8>();
        let (input_port_send, input_port_recv) = mpsc::channel::<u8>();
        let (data_send, data_recv) = mpsc::channel::<u8>();

        Timer {
            state: Some(TimerState {
                count: 0,
                target: 0,
                irq_sent: false,
                h_index,
            }),
            device_comms: Some(DeviceComms {
                irq_send,
                stop_device_recv,
                output_port_recv,
                input_port_recv,
                data_recv,
            }),
            device_handle: ComputerComms {
                irq_recv,
                stop_device_send,
                output_port_send,
                input_port_send,
                data_send,
            },
        }
    }

    pub fn start(&mut self) {
        let mut state = self.state.take().unwrap();
        let device_comms = self.device_comms.take().unwrap();

        std::thread::spawn(move || loop {
            match device_comms
                .stop_device_recv
                .recv_timeout(Duration::from_millis(100))
            {
                Ok(()) | Err(mpsc::RecvTimeoutError::Disconnected) => break,
                Err(mpsc::RecvTimeoutError::Timeout) => {}
            }

            if state.count < state.target {
                state.count += 1;
            }

            if state.count == state.target && !state.irq_sent {
                println!("Done!!!");
                let _ = device_comms.irq_send.send(state.h_index);
                state.irq_sent = true;
            }
        });
    }
}

#[test]
fn interrupt_comm_test() {
    let mut timer = Timer::new(1);
    timer.state.as_mut().unwrap().target = 100;
    timer.start();

    println!("Waiting for irq");

    if let Ok(irq) = timer.device_handle.irq_recv.recv() {
        let _ = timer.device_handle.stop_device_send.send(());
        assert_eq!(irq, 1);
    }
}
