use bitfields::bitfield;

pub const fn megabytes(mb: u64) -> u64 {
    mb * 1024 * 1024
}

pub const fn gigabytes(gb: u64) -> u64 {
    gb * 1024 * 1024 * 1024
}

const GIGABYTE: u64 = 1024 * 1024 * 1024;

#[bitfield(u64)]
#[derive(PartialEq, Eq)]
pub struct PageLine {
    valid: bool,
    readable: bool,
    writable: bool,
    executable: bool,
    user_accessible: bool,
    #[bits(default = false)]
    global: bool,
    #[bits(default = true)]
    accessed: bool,
    #[bits(default = true)]
    dirty: bool,
    #[bits(2)]
    software: u8,
    #[bits(44)]
    page_number: u64,
    #[bits(10)]
    _reserved: u16,
}

impl PageLine {
    pub const fn leaf(physical_address: u64) -> PageLine {
        let ppn = physical_address >> 12;
        PageLineBuilder::new()
            .with_valid(true)
            .with_writable(true)
            .with_executable(true)
            .with_page_number(ppn)
            .build()
    }

    pub const fn pointer(physical_address: u64) -> PageLine {
        let ppn = physical_address >> 12;
        PageLineBuilder::new()
            .with_valid(true)
            .with_page_number(ppn)
            .build()
    }
}

#[repr(align(4096))]
#[repr(C)] // Should have been transparent but that dont work with align.
#[derive(Debug, Clone, Copy)]
pub struct PageTable(pub [PageLine; 512]);

impl PageTable {
    pub const fn all_invalid() -> PageTable {
        PageTable([PageLine::new(); 512])
    }

    pub const fn root_table() -> PageTable {
        // This is a table of Giga pages.
        // The first two is hardware.

        let mut page_table = PageTable::all_invalid();

        page_table.0[0] = PageLine::leaf(0);
        page_table.0[1] = PageLine::leaf(GIGABYTE);

        page_table
    }
}

#[repr(C)]
pub struct Pager<const HARTS: usize> {
    root_pages: [PageTable; HARTS],
}

impl<const HARTS: usize> Pager<HARTS> {
    #[allow(dead_code)]
    pub const fn new() -> Self {
        Pager {
            root_pages: [PageTable::root_table(); HARTS],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_i_counted_right() {
        let byte = 1;
        let kb = byte * 1024;
        let mb = kb * 1024;
        let gb = mb * 1024;

        assert_eq!(megabytes(1), mb);
        assert_eq!(gigabytes(1), gb);
    }

    #[test]
    fn test_page_line_new_is_invalid() {
        let invalid = PageLineBuilder::new_without_defaults()
            .with_valid(false)
            .with_accessed(true)
            .with_dirty(true)
            .build();

        let under_test = PageLine::new();

        assert_eq!(under_test, invalid)
    }
}
