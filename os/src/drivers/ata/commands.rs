use crate::drivers::{
    ata,
    ata::registers::{
        IoReadRegisters,
        IoWriteRegisters,
        ControlRegisters,
        StatusBits, //
    }
};

use x86_64::instructions::port::{
    Port,
    PortReadOnly,
    PortWriteOnly, //
};

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct AtaIdentifyData {
    pub general_config: u16,
    pub obsolete_1: [u16; 9],
    pub serial_number: [u16; 10],
    pub obsolete_2: [u16; 3],
    pub firmware_rev: [u16; 4],
    pub model_number: [u16; 20],
    pub max_multi_sector: u16,
    pub trusted_computing: u16,
    pub capabilities: u16,
    pub capabilities_ext: u16,
    pub obsolete_3: [u16; 9],
    pub lba28_sectors: u32,
    pub obsolete_4: [u16; 21],
    pub command_sets_supported: u16,
    pub command_sets_ext: [u16; 16],
    pub lba48_sectors: u64,
    pub remaining: [u16; 152],
}

const _: () = assert!(core::mem::size_of::<AtaIdentifyData>() == 512);

pub fn identify(target: ata::Head) -> AtaIdentifyData {
    let mut port_sector_count = PortWriteOnly::new(IoWriteRegisters::SectorCount as u16);
    let mut port_lba_low = PortWriteOnly::new(IoWriteRegisters::LbaLow as u16);
    let mut port_lba_mid = PortWriteOnly::new(IoWriteRegisters::LbaMid as u16);
    let mut port_lba_high = PortWriteOnly::new(IoWriteRegisters::LbaHigh as u16);
    let mut port_head = PortWriteOnly::new(IoWriteRegisters::Head as u16);
    let mut port_command = PortWriteOnly::new(IoWriteRegisters::Command as u16);

    let mut port_data = PortReadOnly::<u16>::new(IoReadRegisters::Data as u16);
    let mut port_alt = PortReadOnly::<u8>::new(ControlRegisters::Alt as u16);

    ata::wait_busy();

    // Select drive
    unsafe { port_head.write(target as u8) };

    // 400ns delay after drive selection
    for _ in 0..4 {
        unsafe { port_alt.read() };
    }

    // No drive responds on the selected head when the status reads 0
    if unsafe { port_alt.read() } == 0x00 {
        panic!("No drive present on {:?}", target);
    }

    // Zero out Sector Count and LBA
    unsafe {
        port_sector_count.write(0x00 as u8);
        port_lba_low.write(0x00 as u8);
        port_lba_mid.write(0x00 as u8);
        port_lba_high.write(0x00 as u8);
    }

    // Send IDENTIFY command
    unsafe { port_command.write(0xEC as u8) };

    // 400ns delay before polling status
    for _ in 0..4 {
        unsafe { port_alt.read() };
    }

    let status = ata::wait_drq();

    if (status & (1 << StatusBits::Err as u8)) != 0 {
        panic!("Drive {:?} failed IDENTIFY, status: {:#010b}", target, status);
    }

    // Read output identifier data
    let mut buf = [0u16; 256];
    for word in buf.iter_mut() {
        *word = unsafe { port_data.read() };
    }

    unsafe { core::mem::transmute(buf) }
}

pub fn read_lba28_sector(target: ata::Head, lba: u32, buf: &mut [u8; 512]) {
    assert!(lba <= 0x0FFF_FFFF, "LBA exceeds 28-bit limit");

    let mut port_sector_count = PortWriteOnly::new(IoWriteRegisters::SectorCount as u16);
    let mut port_lba_low = PortWriteOnly::new(IoWriteRegisters::LbaLow as u16);
    let mut port_lba_mid = PortWriteOnly::new(IoWriteRegisters::LbaMid as u16);
    let mut port_lba_high = PortWriteOnly::new(IoWriteRegisters::LbaHigh as u16);
    let mut port_head = PortWriteOnly::new(IoWriteRegisters::Head as u16);
    let mut port_command = PortWriteOnly::new(IoWriteRegisters::Command as u16);

    let mut port_data = PortReadOnly::<u16>::new(IoReadRegisters::Data as u16);
    let mut port_alt = PortReadOnly::<u8>::new(ControlRegisters::Alt as u16);

    ata::wait_busy();

    // Select drive
    unsafe { port_head.write(target as u8) };

    for _ in 0..4 {
        unsafe { port_alt.read() };
    }

    // Send LBA
    unsafe {
        port_sector_count.write(1 as u8);
        port_lba_low.write((lba & 0xFF) as u8);
        port_lba_mid.write(((lba >> 8) & 0xFF) as u8);
        port_lba_high.write(((lba >> 16) & 0xFF) as u8);
    }

    // Send READ SECTORS command
    unsafe { port_command.write(0x20 as u8) };

    for _ in 0..4 {
        unsafe { port_alt.read() };
    }

    ata::wait_drq();

    for chunk in buf.chunks_exact_mut(2) {
        let word = unsafe { port_data.read() };
        chunk.copy_from_slice(&word.to_le_bytes());
    }
}