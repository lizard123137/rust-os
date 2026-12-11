use crate::{
    drivers::ata,
    print,
    println, //
};

#[repr(C, packed)]
#[derive(Clone, Copy)]
struct BootSector {
    bootjmp: [u8; 3],
    oem_name: [u8; 8],
    bytes_per_sector: u16,
    sectors_per_cluster: u8,
    reserved_sector_count: u16,
    table_count: u8,
    root_entry_count: u16,
    total_sectors_16: u16,
    media_type: u8,
    table_size_16: u16,
    sectors_per_track: u16,
    head_size_count: u16,
    hidden_sector_count: u32,
    total_sectors_32: u32,
    extended_section: [u8; 54],
    boot_code: [u8; 420],
    boot_signature: u16,
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
struct ExtendedBootSector32 {
    table_size_32: u32,
    extended_flags: u16,
    fat_version: u16,
    root_cluster: u32,
    fat_info: u16,
    backup_bs_sector: u16,
    reserved_0: [u8; 12],
    drive_number: u8,
    reserved_1: u8,
    boot_signature: u8,
    volume_id: u32,
    volume_label: [u8; 11],
    fat_type_label: [u8; 8],
}

pub fn init() {
    let mut sector = [0u8; 512];

    ata::commands::read_lba28_sector(ata::Head::Slave, 0, &mut sector);

    let boot_sector: BootSector = unsafe { core::mem::transmute(sector) };
    let oem_name = boot_sector.oem_name;

    println!();
    println!("==== FAT ====");
    
    print!("OEM Name: ");
    for byte in oem_name {
        print!("{}", byte as char);
    }
    println!();

    let ext32: ExtendedBootSector32 = unsafe { core::mem::transmute(boot_sector.extended_section) };
    let fat_label = ext32.fat_type_label;

    print!("FAT label: ");
    for byte in fat_label {
        print!("{}", byte as char);
    }
    println!();
}