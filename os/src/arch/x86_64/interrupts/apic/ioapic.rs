use crate::{
    arch::interrupts::acpi::ACPI_INFO,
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

// fn ioapic_read_reg(
//     ioapic_base: usize,
//     reg: u32,
// ) -> u32 {
//     reg
// }

// fn ioapic_write_reg(
//     ioapic_base: usize,
//     reg: u32,
//     value: u32,
// ) {
//     let virt_reg = ioapic_base as u64 + reg as u64;
//     let addr_reg_ptr = virt_reg as *mut u32;
//     unsafe { core::ptr::write_volatile(addr_reg_ptr, reg) }


// }

// fn ioapic_redirect_write(
//     ioapic_base: usize,
//     redirect: u32,
//     vector: u32,
//     dest_apic_id: u8,

// ) {
//     let redirect_low = vector |
//                        (0 << 8) |   // Normal mode
//                        (0 << 11) |  // Physical destination mode
//                        (0 << 13) |  // Active high
//                        (0 << 15) |  // Edge triggered
//                        (0 << 16);   // Unmasked

//     ioapic_write_reg(
//         ioapic_base,
//         Registers::RedirectStart as u32 + 2 * redirect,
//         redirect_low,
//     );

//     let redirect_high = (dest_apic_id as u32) << 24;

//     ioapic_write_reg(
//         ioapic_base,
//         Registers::RedirectStart as u32 + 2 * redirect + 1,
//         redirect_high,
//     );
// }

pub fn init() {
    let io_apics = &ACPI_INFO
        .r#try()
        .expect("ACPI_INFO not initialized")
        .io_apics;

    for io_apic in io_apics.iter().flatten() {
        let addr = io_apic.addr;
        map_mmio(addr.into(), 4096);
    }
}