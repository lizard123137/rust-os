use core::fmt;

// TODO move this struct out of fat32.rs
#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct BootSector {
    pub bootjmp: [u8; 3],
    pub oem_name: [u8; 8],
    pub bytes_per_sector: u16,
    pub sectors_per_cluster: u8,
    pub reserved_sector_count: u16,
    pub table_count: u8,
    pub root_entry_count: u16,
    pub total_sectors_16: u16,
    pub media_type: u8,
    pub table_size_16: u16,
    pub sectors_per_track: u16,
    pub head_size_count: u16,
    pub hidden_sector_count: u32,
    pub total_sectors_32: u32,
    pub extended_section: [u8; 54],
    pub boot_code: [u8; 420],
    pub boot_signature: u16,
}

impl fmt::Debug for BootSector {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BootSector")
            .field("oem_name", &core::str::from_utf8(&self.oem_name).unwrap_or("<invalid>"))
            .finish()
    }
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct ExtendedBootSector32 {
    pub table_size_32: u32,
    pub extended_flags: u16,
    pub fat_version: u16,
    pub root_cluster: u32,
    pub fat_info: u16,
    pub backup_bs_sector: u16,
    reserved_0: [u8; 12],
    pub drive_number: u8,
    reserved_1: u8,
    pub boot_signature: u8,
    pub volume_id: u32,
    pub volume_label: [u8; 11],
    pub fat_type_label: [u8; 8],
}

