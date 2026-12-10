#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockError {
    NoDrive,
    OutOfBounds,
    BufferTooSmall,
    DeviceError(u8),
    Unsupported,
}

pub trait BlockDevice {
    fn sector_size(&self) -> usize {
        512
    }

    fn sectors_count(&self) -> u32;

    fn read_sectors(&mut self, lba: u32, count: u8, buf: &mut [u8]) -> Result<(), BlockError>;

    fn write_sectors(&mut self, _lba: u32, _count: u8, _buf: &[u8]) -> Result<(), BlockError> {
        Err(BlockError::Unsupported)
    }
}