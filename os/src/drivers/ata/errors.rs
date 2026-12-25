#[allow(dead_code)]
#[derive(Debug, Clone, Copy)]
#[repr(u8)]
pub enum ErrorBits {
    Amnf,
    Tkznf,
    Abrt,
    Mcr,
    Idnf,
    Mc,
    Unc,
    Bbk,
}

impl ErrorBits {
    pub const fn as_str(&self) -> &'static str {
        match self {
            ErrorBits::Amnf => "Address mark not found",
            ErrorBits::Tkznf => "Track zero not found",
            ErrorBits::Abrt => "Aborted command",
            ErrorBits::Mcr => "Media change request",
            ErrorBits::Idnf => "ID not found",
            ErrorBits::Mc => "Media changed",
            ErrorBits::Unc => "Uncorrectable data error",
            ErrorBits::Bbk => "Bad Block detected",
        }
    }
}