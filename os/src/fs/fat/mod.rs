use crate::{
    drivers::ata,
    print,
    println, //
};

use fat32::{BootSector, ExtendedBootSector32};
use files::DirectoryEntry;

mod fat32;
mod files;

pub fn init() {
}

pub struct FatFs {
    pub bytes_per_sector: u32,
    pub sectors_per_cluster: u32,
    pub fat_start_lba: u32,
    pub first_data_sector: u32,
    pub root_cluster: u32,
}

// TODO For now we hard coded the use of ATA slave head
// TODO At some point we should support other drives  
impl FatFs {
    pub fn new() -> Self {
        let mut boot_sector_raw = [0u8; 512];
        ata::commands::read_lba28_sector(ata::Head::Slave, 0, &mut boot_sector_raw);

        let boot_sector: BootSector = unsafe { core::mem::transmute(boot_sector_raw) };
        println!("{:?}", boot_sector);

        if boot_sector.table_size_16 != 0 {
            panic!("Only FAT32 supported!");
        }
        
        let fat32_ext: ExtendedBootSector32 = unsafe { core::mem::transmute(boot_sector.extended_section) };


        let total_sectors = if boot_sector.total_sectors_16 == 0 {
            boot_sector.total_sectors_32
        } else {
            boot_sector.total_sectors_16 as u32
        };

        let fat_size = fat32_ext.table_size_32;
        
        // No partition
        let fat_start_lba = boot_sector.reserved_sector_count as u32;
        let first_data_sector = fat_start_lba + (boot_sector.table_count as u32 * fat_size);

        Self {
            bytes_per_sector: boot_sector.bytes_per_sector as u32,
            sectors_per_cluster: boot_sector.sectors_per_cluster as u32,
            fat_start_lba: fat_start_lba,
            first_data_sector: first_data_sector,
            root_cluster: fat32_ext.root_cluster,
        }
    }

    pub fn read_file(&self, entry: &DirectoryEntry, buf: &mut [u8]) -> usize {
        // TODO add buffer size check

        let mut current_cluster = ((entry.first_cluster_high as u32) << 16)
            | (entry.first_cluster_low as u32);

        let mut bytes_read = 0 as usize;
        let mut sector = [0u8; 512];

        // TODO add LBA bounds check
        while bytes_read < entry.file_size as usize {
            let base_lba = self.first_data_sector + ((current_cluster - 2) * self.sectors_per_cluster);

            for s in 0..self.sectors_per_cluster {
                if bytes_read >= entry.file_size as usize {
                    break;
                }

                ata::commands::read_lba28_sector(ata::Head::Slave, base_lba + s, &mut sector);

                let remaining = entry.file_size as usize - bytes_read;
                let to_copy = remaining.min(512) as usize;

                buf[bytes_read..bytes_read + to_copy].copy_from_slice(&sector[..to_copy]);
                bytes_read += to_copy;
            }

            if bytes_read < entry.file_size as usize {
                current_cluster = self.next_cluster(current_cluster);
            }
        }

        bytes_read
    }

    pub fn find_entry(&self, path: &str) -> Option<DirectoryEntry> {
        let mut current_cluster = self.root_cluster;
        let root_lba = self.first_data_sector + ((self.root_cluster - 2) * self.sectors_per_cluster);

        let mut parts = path
            .split('/')
            .filter(|s| !s.is_empty())
            .peekable();

        parts.peek()?;

        while let Some(part) = parts.next() {
            let is_last = parts.peek().is_none();
            let entry = self.find_in_dir(current_cluster, part)?;

            if is_last {
                return Some(entry);
            }

            if entry.attributes & (1 << files::FileAttributeFlags::Directory as u8) == 0 {
                return None;
            }

            current_cluster = ((entry.first_cluster_high as u32) << 16)
                | (entry.first_cluster_low as u32);
        }
    
        None
    }

    fn find_in_dir(&self, cluster: u32, name: &str) -> Option<DirectoryEntry> {
        let mut sector = [0u8; 512];
        let cluster_lba = self.first_data_sector + (cluster - 2) * self.sectors_per_cluster;

        let mut name_parts = name.split('.');
        let base = name_parts.next()?.to_ascii_uppercase();
        let ext = name_parts.next().unwrap_or("").to_ascii_uppercase();

        // TODO validate passed name

        for s in 0..self.sectors_per_cluster {
            ata::commands::read_lba28_sector(ata::Head::Slave, cluster_lba + s, &mut sector);
        
            let entries: &[DirectoryEntry; 16] = unsafe {
                &*(sector.as_ptr() as *const [DirectoryEntry; 16])
            };

            for entry in entries {
                let entry_base = entry.name[0..8].trim_ascii_end();
                let entry_ext = entry.name[8..11].trim_ascii_end();

                if entry_base == base.as_bytes() && entry_ext == ext.as_bytes() {
                    return Some(*entry);
                }
            }
        }

        None
    }

    fn next_cluster(&self, cluster: u32) -> u32 {
        let fat_offset = cluster * 4;
        let fat_sector = self.fat_start_lba + (fat_offset / self.bytes_per_sector);
        let entry_offset = (fat_offset % self.bytes_per_sector) as usize;

        let mut sector = [0u8; 512];
        ata::commands::read_lba28_sector(ata::Head::Slave, fat_sector, &mut sector);

        let raw = u32::from_le_bytes(
            sector[entry_offset..entry_offset + 4].try_into().unwrap()
        );

        raw & 0x0FFF_FFFF
    }
}