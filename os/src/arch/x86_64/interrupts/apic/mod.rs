use x86_64::instructions::port::PortWriteOnly;

pub mod lapic;
pub mod ioapic;

pub fn init() {
    // Disable old 8259 PIC
    let mut pic_master_data = PortWriteOnly::<u8>::new(0x21);
    let mut pic_slave_data = PortWriteOnly::<u8>::new(0xA1);
    unsafe {
        pic_master_data.write(0xFF);
        pic_slave_data.write(0xFF);
    }
    // Initialize APIC
    lapic::init();
    ioapic::init();
    x86_64::instructions::interrupts::enable();
}

pub fn end_of_interrupt() {
    lapic::lapic_write_reg(lapic::Registers::Eoi, 0);
}