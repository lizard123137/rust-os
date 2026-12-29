pub mod lapic;

use x86_64::VirtAddr;

use crate::{
    arch::interrupts::acpi::{
        Madt,
        Rsdp,
        SdtHeader, //
    },
    println, //
};

// TODO move ACPI related logic to acpi.rs
// No these are not AI comments...
// There's a lot happening here and I needed comments to keep track of it
pub fn init(phys_mem_offset: VirtAddr, rsdp_addr: u64) {
    // TODO map APIC memory Page
    // ! We need to map the APIC memory before switching to LAPIC
    // ! Otherwise it will PageFault
    lapic::lapic_enable().expect("failed to enable local APIC");

    // Get RSDP
    let virt_rsdp_addr = phys_mem_offset + rsdp_addr;
    let rsdp_ptr = virt_rsdp_addr.as_u64() as *const Rsdp;
    let rsdp = unsafe { core::ptr::read_unaligned(rsdp_ptr) };

    // Use RSDP to get RSDT
    if rsdp.revision != 0 {
        panic!("RSDT not supported, use XSDT instead");
    }
    let virt_rsdt_addr = phys_mem_offset + rsdp.rsdt_address.into();
    let rsdt_ptr = virt_rsdt_addr.as_u64() as *const SdtHeader;
    let sdt_header = unsafe { core::ptr::read_unaligned(rsdt_ptr) };

    let sdt_header_size = core::mem::size_of::<SdtHeader>();

    // Get ptr to ACPI records
    let length = sdt_header.length;
    let rsdt_tab_length = (length as usize - sdt_header_size) / 4;
    let virt_rsdt_tab_addr = virt_rsdt_addr + sdt_header_size as u64;
    let rsdt_tab_ptr = virt_rsdt_tab_addr.as_u64() as *const u32;

    // Loop through ACPI records to find MADT
    let mut madt_ptr: *const Madt = core::ptr::null();
    for i in 0..rsdt_tab_length {
        let phys_sdt_addr = unsafe { core::ptr::read_unaligned(rsdt_tab_ptr.wrapping_add(i)) };
        let virt_sdt_addr = phys_mem_offset + phys_sdt_addr.into();
        let sdt_ptr = virt_sdt_addr.as_u64() as *const SdtHeader;
        let sdt = unsafe { core::ptr::read_unaligned(sdt_ptr) };

        let signature = sdt.signature;
        println!("{}", core::str::from_utf8(&signature).unwrap());

        if signature == *b"APIC" {
            madt_ptr = sdt_ptr as *const Madt;
            break;
        }
    }

    // Use MADT to get IO APIC
    // IO APIC is stored in memory right after Madt header
}

pub fn end_of_interrupt() {
    lapic::lapic_write_reg(lapic::Registers::Eoi, 0);
}