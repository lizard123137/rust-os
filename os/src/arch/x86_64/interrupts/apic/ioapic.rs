use crate::{
    arch::interrupts::{
        acpi::ACPI_INFO,
        apic::lapic, //
    },
    memory::mmio::map_mmio,
};

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct IoApic {
    pub entry_type: u8,
    pub length: u8,
    pub id: u8,
    reserved: u8,
    pub addr: u32,
    pub interrupt_base: u32,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Copy)]
#[repr(u32)]
pub enum Registers {
    IoApicId        = 0x00,
    IoApicVersion   = 0x01,
    IoApicArb       = 0x02,
    RedirectStart   = 0x10,
}

fn ioapic_read_reg(
    ioapic_base: usize,
    reg: u32,
) -> u32 {
    let addr_reg_ptr = ioapic_base as *mut u32;
    let data_reg_ptr = (ioapic_base + 0x10) as *mut u32;

    unsafe { core::ptr::write_volatile(addr_reg_ptr, reg) };
    unsafe { core::ptr::read_volatile(data_reg_ptr) }
}

fn ioapic_write_reg(
    ioapic_base: usize,
    reg: u32,
    value: u32,
) {
    let addr_reg_ptr = ioapic_base as *mut u32;
    let data_reg_ptr = (ioapic_base + 0x10) as *mut u32;

    unsafe { core::ptr::write_volatile(addr_reg_ptr, reg) };
    unsafe { core::ptr::write_volatile(data_reg_ptr, value)};
}

fn ioapic_redirect_write(
    ioapic_base: usize,
    redirect: u32,
    vector: u32,
    dest_apic_id: u8,
) {
    let redirect_high = (dest_apic_id as u32) << 24;

    ioapic_write_reg(
        ioapic_base,
        Registers::RedirectStart as u32 + 2 * redirect + 1,
        redirect_high,
    );

    let redirect_low = vector & 0xFF |
                       (0 << 8) |   // Normal mode
                       (0 << 11) |  // Physical destination mode
                       (0 << 13) |  // Active high
                       (0 << 15) |  // Edge triggered
                       (0 << 16);   // Unmasked

    ioapic_write_reg(
        ioapic_base,         
        Registers::RedirectStart as u32 + 2 * redirect,
        redirect_low,
    );
}

pub fn init() {
    let io_apics = &ACPI_INFO
        .r#try()
        .expect("ACPI_INFO not initialized")
        .io_apics;

    let lapic_id = (lapic::lapic_read_reg(lapic::Registers::LapicId) >> 24) as u8;

    for io_apic in io_apics.iter().flatten() {
        let addr = io_apic.addr;
        let virt_addr = map_mmio(addr.into(), 4096);

        // TODO refactor this if we ever have multiple io apic
        // TODO use MADT Entries of type 1 to calculate which io apic to redirect
        // ! hack solution, since we only have one io apic
        if io_apic.interrupt_base == 0 {
            // Keyboard interrupt
            ioapic_redirect_write(virt_addr as usize, 1, 0x21, lapic_id);
            // ATA primary and secondary
            ioapic_redirect_write(virt_addr as usize, 14, 0x2E, lapic_id);
            ioapic_redirect_write(virt_addr as usize, 15, 0x2F, lapic_id);
        }
    }
}