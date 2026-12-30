use spin::Once;
use x86_64::VirtAddr;

use crate::{
    arch::interrupts::apic::ioapic::IoApic,
    println, //
};

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct Rsdp {
    pub signature: [u8; 8],
    pub checksum: u8,
    pub oem_id: [u8; 6],
    pub revision: u8,
    pub rsdt_address: u32,
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct Xsdp {
    pub signature: [u8; 8],
    pub checksum: u8,
    pub oem_id: [u8; 6],
    pub revision: u8,
    pub rsdt_address: u32,
    pub length: u32,
    pub xsdt_address: u64,
    pub extended_checksum: u8,
    reserved: [u8; 3],
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct SdtHeader {
    pub signature: [u8; 4],
    pub length: u32,
    pub revision: u8,
    pub checksum: u8,
    pub oem_id: [u8; 6],
    pub oem_table_id: [u8; 8],
    pub oem_revision: u32,
    pub creator_id: u32,
    pub creator_revision: u32,
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct Madt {
    pub signature: [u8; 4],
    pub length: u32,
    pub revision: u8,
    pub checksum: u8,
    pub oem_id: [u8; 6],
    pub oem_table_id: [u8; 8],
    pub oem_revision: u32,
    pub creator_id: u32,
    pub creator_revision: u32,
    pub local_apic_address: u32,
    pub flags: u32,
}

pub struct AcpiInfo {
    // Root table
    pub root_table_addr: u32,
    pub is_xsdt: bool,
    // MADT
    pub lapic_addr: u32,
    pub io_apics: [Option<IoApic>; 4],
}

pub static ACPI_INFO: Once<AcpiInfo> = Once::new();

pub fn init(phys_mem_offset: VirtAddr, rsdp_addr: u64) {
    let mut acpi_info = AcpiInfo {
        root_table_addr: 0,
        is_xsdt: false,
        lapic_addr: 0,
        io_apics: [None; 4],
    };
    
    // Get RSDP
    let virt_rsdp_addr = phys_mem_offset + rsdp_addr;
    let rsdp_ptr = virt_rsdp_addr.as_u64() as *const Rsdp;
    let rsdp = unsafe { core::ptr::read_unaligned(rsdp_ptr) };

    // Use RSDP to get RSDT
    if rsdp.revision != 0 {
        panic!("RSDT not supported, use XSDT instead");
    }
    acpi_info.root_table_addr = rsdp.rsdt_address;
    acpi_info.is_xsdt = false;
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

    assert!(!madt_ptr.is_null(), "MADT not found");

    // Use MADT to get IO APIC
    let madt = unsafe { core::ptr::read_unaligned(madt_ptr) };
    acpi_info.lapic_addr = madt.local_apic_address;
    println!("LAPIC ADDR: {:x}", acpi_info.lapic_addr);

    // Loop over MADT entries
    let madt_base = madt_ptr as *const u8;
    let madt_end = unsafe { madt_base.add(madt.length as usize) };
    let mut ptr = unsafe { madt_base.add(core::mem::size_of::<Madt>()) };

    let mut acpi_ioapic_cnt = 0;
    while ptr < madt_end {
        let entry_type = unsafe { *ptr };
        let record_len = unsafe { *ptr.add(1) };

        match entry_type {
            1 => {
                let ioapic_ptr = ptr as *const IoApic;
                let ioapic = unsafe { core::ptr::read_unaligned(ioapic_ptr) };
                acpi_info.io_apics[acpi_ioapic_cnt] = Some(ioapic);
                
                let addr_temp = ioapic.addr;
                println!("IO APIC {} ADDR: {:x}", acpi_ioapic_cnt, addr_temp);

                acpi_ioapic_cnt += 1;
            },
            _ => {}
        }

        ptr = unsafe { ptr.add(record_len as usize) };
    }

    ACPI_INFO.call_once(|| acpi_info);
}