use std::{
    fs::File,
    io::{Read, Seek, SeekFrom, Write},
};

use crate::{core::cpu::registers::Segmented16Bits, devices::Device};

#[derive(Debug)]
pub struct SixteenBitsRegister {
    pub low: u8,
    pub high: u8,
}

impl SixteenBitsRegister {
    pub fn new() -> Self {
        SixteenBitsRegister { low: 0, high: 0 }
    }
}

impl Segmented16Bits for SixteenBitsRegister {
    fn read_high(&self) -> u8 {
        self.high
    }

    fn read_low(&self) -> u8 {
        self.low
    }

    fn write_to_low(&mut self, val: u8) {
        self.low = val;
    }

    fn write_to_high(&mut self, val: u8) {
        self.high = val;
    }
}

#[derive(Debug)]
pub struct DiskState {
    pub sector_size: u16,
    pub sector_number: SixteenBitsRegister,
    pub file: File,
    pub buffer_register: [u8; 256],
    pub buffer_index: u8,
}
pub enum DiskPorts {
    SectorNumberLow = 11,
    SectorNumberHigh = 10,
    ReadSectorIntoBuffer = 12,
    WriteBufferToSector = 13,
    BufferIndex = 14,
    BufferData = 15,
}

pub struct Disk {
    pub device: Device<DiskState>,
}

impl Disk {
    pub fn new() -> Self {
        Disk {
            device: Device::new(
                DiskState {
                    sector_size: 256,
                    file: File::open(concat!(env!("CARGO_MANIFEST_DIR"), "/src/devices/disk.img"))
                        .expect("Error creating disk"),
                    buffer_register: [0; 256],
                    sector_number: SixteenBitsRegister::new(),
                    buffer_index: 0,
                },
                100,
            ),
        }
    }

    pub fn start(&mut self) {
        self.device.start(|state, device_comms| {
            if let Ok(in_port) = device_comms.input_port_recv.try_recv() {
                device_comms.acknowledge();

                //Write to sector number low byte
                if in_port == DiskPorts::SectorNumberLow as u8 {
                    let data = device_comms.data_recv.recv().unwrap();
                    state.sector_number.write_to_low(data);
                }

                //Write to sector number high byte
                if in_port == DiskPorts::SectorNumberHigh as u8 {
                    let data = device_comms.data_recv.recv().unwrap();
                    state.sector_number.write_to_high(data);
                }

                // Read sector into buffer
                if in_port == DiskPorts::ReadSectorIntoBuffer as u8 {
                    let data = device_comms.data_recv.recv().unwrap();
                    state.sector_number.write_to_high(data);
                    let offset = (state.sector_number.read() * state.sector_size) as u64;
                    state.file.seek(SeekFrom::Start(offset)).unwrap();
                    state.file.read_exact(&mut state.buffer_register).unwrap();
                }

                // Write buffer to sector
                if in_port == DiskPorts::WriteBufferToSector as u8 {
                    let data = device_comms.data_recv.recv().unwrap();
                    state.sector_number.write_to_high(data);
                    let offset = (state.sector_number.read() * state.sector_size) as u64;
                    state.file.seek(SeekFrom::Start(offset)).unwrap();
                    state.file.write_all(&state.buffer_register).unwrap();
                }

                // Set buffer index
                if in_port == DiskPorts::BufferIndex as u8 {
                    let data = device_comms.data_recv.recv().unwrap();
                    state.buffer_index = data;
                }

                // Write to buffer at selected index
                if in_port == DiskPorts::BufferData as u8 {
                    let data = device_comms.data_recv.recv().unwrap();
                    println!("Writing {data} to buffer at index {}", state.buffer_index);
                    state.buffer_register[state.buffer_index as usize] = data;
                }

                //Match version
            }

            if let Ok(out_port) = device_comms.output_port_recv.try_recv() {
                device_comms.acknowledge();

                // Read from buffer at selected index
                if out_port == DiskPorts::BufferIndex as u8 {
                    let _ = device_comms
                        .data_send
                        .send(state.buffer_register[state.buffer_index as usize]);
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::{Disk, DiskPorts, DiskState, SixteenBitsRegister};
    use crate::{
        computer::Computer,
        core::{cpu::registers::Segmented16Bits, cu::Opcodes},
        devices::Device,
    };
    use std::{
        fs::{self, OpenOptions},
        path::PathBuf,
        sync::atomic::{AtomicU64, Ordering},
    };

    static NEXT_IMAGE_ID: AtomicU64 = AtomicU64::new(0);

    struct TemporaryDiskImage(PathBuf);

    impl TemporaryDiskImage {
        fn new(contents: &[u8]) -> Self {
            let id = NEXT_IMAGE_ID.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir()
                .join(format!("sap-2-disk-test-{}-{id}.img", std::process::id()));
            fs::write(&path, contents).expect("create temporary disk image");
            Self(path)
        }
    }

    impl Drop for TemporaryDiskImage {
        fn drop(&mut self) {
            let _ = fs::remove_file(&self.0);
        }
    }

    fn disk_with_image(image: &TemporaryDiskImage) -> Disk {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .open(&image.0)
            .expect("open temporary disk image");

        Disk {
            device: Device::new(
                DiskState {
                    sector_size: 256,
                    sector_number: SixteenBitsRegister::new(),
                    file,
                    buffer_register: [0; 256],
                    buffer_index: 0,
                },
                100,
            ),
        }
    }

    fn send_input_and_wait(disk: &Disk, port: u8, data: u8) {
        disk.device.input_data_blocking(port, data);
        // disk.device
        //     .computer_comms
        //     .acknowledge_recv
        //     .recv()
        //     .expect("receive disk input acknowledgement");
    }

    fn read_sector_into_buffer(disk: &Disk, sector: u16) {
        let [high, low] = sector.to_be_bytes();
        send_input_and_wait(disk, DiskPorts::SectorNumberLow as u8, low);
        // The read command supplies the sector's high byte on port 12.
        send_input_and_wait(disk, DiskPorts::ReadSectorIntoBuffer as u8, high);
    }

    // #[test]
    // fn sixteen_bit_sector_register_combines_high_and_low_bytes() {
    //     let mut register = SixteenBitsRegister::new();

    //     register.write(0x1234);

    //     assert_eq!(register.read_low(), 0x34);
    //     assert_eq!(register.read_high(), 0x12);
    //     assert_eq!(register.read(), 0x1234);
    // }

    #[test]
    fn buffer_ports_write_and_read_the_selected_byte() {
        let image = TemporaryDiskImage::new(&[]);
        let mut disk = disk_with_image(&image);
        disk.start();

        // Port 14 selects a byte in the disk buffer; port 15 writes that byte.
        send_input_and_wait(&disk, DiskPorts::BufferIndex as u8, 0x2A);
        send_input_and_wait(&disk, DiskPorts::BufferData as u8, 0xC7);

        // Port 14 reads the byte at the currently selected buffer index.
        assert_eq!(
            disk.device
                .output_data_blocking(DiskPorts::BufferIndex as u8),
            Some(0xC7)
        );

        let state = disk.device.stop().expect("disk worker should return state");
        assert_eq!(state.buffer_index, 0x2A);
        assert_eq!(state.buffer_register[0x2A], 0xC7);
    }

    #[test]
    fn read_sector_loads_256_bytes_into_the_buffer() {
        let mut contents = vec![0x11; 512];
        contents[256..].fill(0xA5);
        let image = TemporaryDiskImage::new(&contents);
        let mut disk = disk_with_image(&image);
        disk.start();

        // Port 10 sets the low sector byte; port 12 supplies the high byte
        // and reads the selected sector into the 256-byte buffer.
        read_sector_into_buffer(&disk, 1);

        let state = disk.device.stop().expect("disk worker should return state");
        assert_eq!(state.sector_number.read(), 1);
        assert_eq!(state.buffer_register, [0xA5; 256]);
    }

    #[test]
    fn write_sector_persists_the_buffer_to_the_selected_sector() {
        let contents = vec![0x11; 512];
        let image = TemporaryDiskImage::new(&contents);
        let mut disk = disk_with_image(&image);
        disk.start();

        // Load sector 1 first so changing one buffer byte preserves the others.
        read_sector_into_buffer(&disk, 1);
        // Port 14 selects the buffer index to write to
        send_input_and_wait(&disk, DiskPorts::BufferIndex as u8, 7);
        // Port 15 writes the byte 0xCC to the selected buffer index.
        send_input_and_wait(&disk, DiskPorts::BufferData as u8, 0xCC);
        // Port 13 supplies the sector's high byte and writes the buffer back.
        let [high, _] = 1_u16.to_be_bytes();
        send_input_and_wait(&disk, DiskPorts::WriteBufferToSector as u8, high);

        let state = disk.device.stop().expect("disk worker should return state");
        drop(state);

        let written_image = fs::read(&image.0).expect("read temporary disk image");
        assert_eq!(&written_image[..256], &[0x11; 256]);
        assert_eq!(written_image[256 + 7], 0xCC);
        assert!(written_image[256..]
            .iter()
            .enumerate()
            .all(|(index, byte)| index == 7 || *byte == 0x11));
    }

    #[test]
    fn disk_buffer_round_trips_through_out_and_in_instructions() {
        let image = TemporaryDiskImage::new(&vec![0; 256]);
        let mut computer = Computer::new();
        computer.devices.disk = disk_with_image(&image);

        let program = [
            Opcodes::LDA as u8,
            5,
            Opcodes::OUT as u8,
            DiskPorts::BufferIndex as u8,
            Opcodes::LDA as u8,
            0xAB,
            Opcodes::OUT as u8,
            DiskPorts::BufferData as u8,
            Opcodes::LDA as u8,
            0, // clear A so the IN result must come from the device
            Opcodes::IN as u8,
            DiskPorts::BufferIndex as u8,
        ];
        computer.load_program(
            program
                .iter()
                .enumerate()
                .map(|(address, byte)| (address as u16, *byte))
                .collect(),
        );
        computer.init();

        // Execute both OUT instructions, clear A, and read the byte back.
        for _ in 0..42 {
            computer.step();
        }

        let actual = computer.cpu.registers.a.read();
        computer.devices.stop();

        assert_eq!(actual, 0xAB);
    }
}
