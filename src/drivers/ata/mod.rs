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

mod commands;
mod errors;
mod interrupts;
mod registers;

#[derive(Debug, Clone, Copy)]
#[repr(u8)]
enum Head {
    Master = 0xE0,
    Slave = 0xF0,
}

fn wait_busy() {
    let mut status = PortReadOnly::<u8>::new(IoReadRegisters::Status as u16);
    while (unsafe { status.read() } & StatusBits::Bsy as u8) << StatusBits::Bsy as u8 != 0 {
        // Halt until next timer interrupt or other event
        x86_64::instructions::hlt();
    }
}

fn wait_drq() {
    let mut status = PortReadOnly::<u8>::new(IoReadRegisters::Status as u16);
    while (unsafe { status.read() } & StatusBits::Drq as u8) << StatusBits::Drq as u8 == 0 {
        // Halt until next timer interrupt or other event
        x86_64::instructions::hlt();
    }
}

pub fn init() {
    let identifier = commands::identify(Head::Slave);

    let raw_model: [u16; 20] = identifier.model_number;

    for word in raw_model {
        print!("{:04X} ", word);
    }
    println!();
}
