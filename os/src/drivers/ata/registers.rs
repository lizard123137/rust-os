const BASE_IO: u16 = 0x1F0;
const BASE_CONTROL: u16 = 0x3F6;

#[allow(dead_code)]
#[derive(Debug, Clone, Copy)]
#[repr(u16)]
pub enum IoReadRegisters {
    Data = BASE_IO,
    Error,
    SectorCount,
    LbaLow,
    LbaMid,
    LbaHigh,
    Drive,
    Status,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Copy)]
#[repr(u16)]
pub enum IoWriteRegisters {
    Data = BASE_IO,
    Features,
    SectorCount,
    LbaLow,
    LbaMid,
    LbaHigh,
    Head,
    Command,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Copy)]
#[repr(u16)]
pub enum ControlRegisters {
    Alt = BASE_CONTROL,
    Address,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Copy)]
#[repr(u8)]
pub enum StatusBits {
    Err,
    Idx,
    Corr,
    Drq,
    Srv,
    Df,
    Rdy,
    Bsy,
}