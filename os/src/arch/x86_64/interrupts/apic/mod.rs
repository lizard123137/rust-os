pub mod lapic;
pub mod ioapic;

pub fn init() {
    lapic::init();
    ioapic::init();
}

pub fn end_of_interrupt() {
    lapic::lapic_write_reg(lapic::Registers::Eoi, 0);
}