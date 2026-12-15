use crate::{
    core::cpu::{registers::Segmented16Bits, State, CPU},
    devices::Devices,
    interrupts::InterruptController,
    memory::index::{
        from_main_program_base_address_relative, InMemoryBaseAddress, MemoryInterface,
    },
};

pub struct Computer {
    pub cpu: CPU,
    pub memory: MemoryInterface,
    pub interrupts_controller: InterruptController,
    pub devices: Devices,
    pub state: State,
    pub int_req: bool,
    pub int_ack: bool,
}

impl Computer {
    pub fn new() -> Self {
        Computer {
            cpu: CPU::new(),
            memory: MemoryInterface::new(),
            interrupts_controller: InterruptController::new(),
            devices: Devices::new(),
            state: State::Stopped,
            int_req: false,
            int_ack: false,
        }
    }

    pub fn listen_for_irqs(&mut self) {
        //IRQ Lines
        let irq_recvs = vec![
            &self.devices.timer.device.computer_comms.irq_recv,
            &self.devices.disk.device.computer_comms.irq_recv,
            //  &self.devices.keyboard.device.computer_comms.irq_recv,
        ];
        // if let Ok(()) = self.devices.timer.device.computer_comms.irq_recv.try_recv() {
        //     self.interrupts_controller.request_irq(0);
        // }
        let mut i = 0;
        for irq_recv in irq_recvs {
            if let Ok(()) = irq_recv.try_recv() {
                self.interrupts_controller.request_irq(i);
            }
            i += 1;
        }
    }

    pub fn input_into_devices(&mut self, port: u8, data: u8) {
        // let devices = vec![
        //     &self.devices.timer.device,
        //     //  &self.devices.keyboard.device.computer_comms.input_port_recv,
        // ];
        // for input_port in devices {
        //     devices.input_data(port, data);
        // }

        if (0..=9).contains(&port) {
            self.devices.timer.device.input_data_blocking(port, data);
        }

        if (10..=20).contains(&port) {
            self.devices.disk.device.input_data_blocking(port, data);
        }
    }

    pub fn output_from_devices(&mut self, port: u8) -> Result<u8, ()> {
        if (0..=10).contains(&port) {
            if let Some(data) = self.devices.timer.device.output_data_blocking(port) {
                return Ok(data);
            }
        }

        if (11..=20).contains(&port) {
            if let Some(data) = self.devices.disk.device.output_data_blocking(port) {
                return Ok(data);
            }
        }
        Err(())
    }

    pub fn load_program(&mut self, program: Vec<(u16, u8)>) {
        for (addr, byte) in program {
            self.memory
                .ram
                .write(from_main_program_base_address_relative(addr), byte);
        }
    }

    pub fn clr(&mut self) {
        self.cpu.sequencer.clear();
    }

    // Acknowledge the interrupt after the instruction is executed
    pub fn acknowlegde_interrupt_after_instruction(&mut self) {
        if self.cpu.sequencer.state == 0 && self.int_req {
            self.int_ack = true;
            self.int_req = false;
        }
    }

    pub fn handle_interrupt(&mut self) {
        let sp = &mut self.cpu.registers.sp;

        //store pc high byte
        sp.decrement();
        self.memory
            .write(sp.read(), self.cpu.registers.pc.read_high());

        //store pc low byte
        sp.decrement();
        self.memory
            .write(sp.read(), self.cpu.registers.pc.read_low());

        //Vector is read from the CPU's write bus, which is used to determine which interrupt handler to execute. The vector number is used to calculate the address of the interrupt handler in the vector table.
        let vector = self.cpu.wbus.read();
        //Each entry in the vector table is 2 bytes (16 bits) long, so we need to multiply the vector number by 2 to get the correct offset in the vector table.
        let addr_span = 2;

        //We need to calculate the address of the interrupt handler in the vector table. The vector table is located at a specific base address in memory, and each interrupt vector corresponds to a specific offset from that base address. The offset is determined by multiplying the vector number by the size of each entry in the vector table (which is 2 bytes for a 16-bit address).
        let handler_low_addr =
            (InMemoryBaseAddress::IRsVectorTable as isize + (vector * addr_span) as isize) as u16;

        let handler_addr_low = self.memory.read(handler_low_addr);
        let handler_addr_high = self.memory.read(handler_low_addr + 1);

        //Set PC to handler's addr
        self.cpu.registers.pc.write_to_low(handler_addr_low);
        self.cpu.registers.pc.write_to_high(handler_addr_high);
    }

    pub fn next_interrupt(&mut self) {
        if self.int_ack {
            self.cpu
                .wbus
                .write_u8(self.interrupts_controller.isr.unwrap());
            self.handle_interrupt();

            self.interrupts_controller.clear_isr();
            self.int_ack = false;
            return;
        }

        self.interrupts_controller.select_next_irq();

        if self.interrupts_controller.isr.is_some() {
            self.int_req = true;
        }
    }

    pub fn step(&mut self) -> bool {
        match self.state {
            State::Stopped => return true,
            State::Paused => {
                return false;
            }
            State::Running => {}
        }

        //Listen for interrupts from devices
        self.listen_for_irqs();
        //Won't select next interrupt if the CPU is in the middle of executing an instruction. This is to ensure that the CPU completes the current instruction before handling the next interrupt.
        self.next_interrupt();

        match self
            .cpu
            .cu
            .generate_signal(&self.cpu.registers.ir.read(), &self.cpu.sequencer.read())
        {
            Some(op) => {
                //Sequencer Inc
                self.cpu.sequencer.increment(); //for next micro-operation

                //Execute micro-operations
                for signal in op {
                    self.execute(&signal);
                }
            }
            None => {
                //  self.sequencer.clear();
                self.state = State::Stopped;
            }
        }

        self.acknowlegde_interrupt_after_instruction();
        false
    }

    // Initialize the computer
    pub fn init(&mut self) {
        self.cpu.init();
        self.devices.start();
        self.state = State::Running;
    }
}
