use core::fmt;

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct DirectoryEntry {
    pub name: [u8; 11],
    pub attributes: u8,
    nt_reserved: u8,
    creation_time_tenths: u8,
    creation_time: u16,
    creation_date: u16,
    last_access_date: u16,
    pub first_cluster_high: u16,
    last_write_time: u16,
    last_write_date: u16,
    pub first_cluster_low: u16,
    pub file_size: u32,
}

impl fmt::Debug for DirectoryEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DirectoryEntry")
            .field("name", &core::str::from_utf8(&self.name[0..8]).unwrap_or("<invalid>").trim_ascii_end())
            .field("ext", &core::str::from_utf8(&self.name[8..11]).unwrap_or("<invalid>"))
            .field("is_dir", &{ self.attributes & (1 << FileAttributeFlags::Directory as u8) != 0 })
            .field("file_size", &{ self.file_size })
            .finish()
    }
}

// TODO implement LFN
#[allow(dead_code)]
#[repr(u8)]
#[derive(Clone, Copy)]
pub enum FileAttributeFlags {
    ReadOnly,
    Hidden,
    System,
    VolumeID,
    Directory,
    Archive,
}