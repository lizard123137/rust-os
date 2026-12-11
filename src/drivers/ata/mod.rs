use crate::{
    drivers::ata::registers::{
        ControlRegisters,
        IoReadRegisters,
        IoWriteRegisters,
        StatusBits,
    },
    print,
    println,
};

use core::sync::atomic::AtomicU8;
use lazy_static::lazy_static;
use spin::Mutex;
use x86_64::instructions::{
    interrupts::without_interrupts,
    port::{Port, PortReadOnly, PortWriteOnly}
};

pub mod commands;
mod errors;
mod interrupts;
mod registers;

#[derive(Debug, Clone, Copy)]
#[repr(u8)]
pub enum Head {
    Master = 0xE0,
    Slave = 0xF0,
}

fn wait_busy() {
    let mut status_port = PortReadOnly::<u8>::new(IoReadRegisters::Status as u16);

    loop {
        let status = unsafe { status_port.read() };

        if (status & (1 << StatusBits::Bsy as u8)) == 0 {
            break;
        }
        
        // Halt until next timer interrupt or other event
        x86_64::instructions::hlt();
    }
}

fn wait_drq() {
    let mut status_port = PortReadOnly::<u8>::new(IoReadRegisters::Status as u16);

    loop {
        let status = unsafe { status_port.read() };

        if (status & (1 << StatusBits::Bsy as u8)) == 0 && (status & (1 << StatusBits::Drq as u8)) != 0 {
            break;
        }
        
        // Halt until next timer interrupt or other event
        x86_64::instructions::hlt();
    }
}

pub fn init() {
    let identifier = commands::identify(Head::Slave);

    let raw_model: [u16; 20] = identifier.model_number;
    print!("Identified Drive: ");
    for word in raw_model {
        let [hi, lo] = word.to_be_bytes();
        print!("{}{}", hi as char, lo as char);
    }
    println!();
    
    let sector_count_lba28 = identifier.lba28_sectors;
    println!("Drive sector count (LBA28): {}", sector_count_lba28);
    let sector_count_lba48 = identifier.lba48_sectors;
    println!("Drive sector count (LBA48): {}", sector_count_lba48);

    let mut sector = [0u8; 512];
    commands::read_lba28_sector(Head::Slave, 0, &mut sector);

    //for byte in sector {
    //    print!("{:02x} ", byte);
    //}
    println!();
}
