use bitfields::bitfield;

pub const fn megabytes(mb: u64) -> u64 {
    mb * 1024 * 1024
}

pub const fn gigabytes(gb: u64) -> u64 {
    gb * 1024 * 1024 * 1024
}

pub const PAGE: u64 = 4096;
pub const MEGA_PAGE: u64 = PAGE * 512;
pub const GIGA_PAGE: u64 = MEGA_PAGE * 512;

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

    pub const fn root_table(code_table: u64) -> PageTable {
        // This is a table of Giga pages.
        // The first two is hardware.

        let mut page_table = PageTable::all_invalid();

        // This is a table of Giga pages.
        // The first two is hardware.
        page_table.0[0] = PageLine::leaf(0);
        page_table.0[1] = PageLine::leaf(GIGA_PAGE);

        // The next page is the code page.
        page_table.0[2] = PageLine::pointer(code_table);

        page_table
    }

    /// Create an initial page table for the code section
    ///
    /// Start is the start of the page region.
    /// Most likely 0x80000000
    ///
    pub const fn code_table(start: u64) -> PageTable {
        // We don't know how big the code section is so we just identity map the first gig of ram.
        // Later code can clean this up when we know where the code ends.

        let mut page_table = PageTable::all_invalid();
        let mut i = 0;
        while i < 512 {
            page_table.0[i] = PageLine::leaf(start + MEGA_PAGE * i as u64);
            i += 1;
        }

        page_table
    }
}

#[repr(C)]
pub struct Pager<const HARTS: usize> {
    root_pages: [PageTable; HARTS],
    code: PageTable,
    base_address: u64,
}

impl<const HARTS: usize> Pager<HARTS> {
    #[allow(dead_code)]
    pub const fn new(base_address: u64) -> Self {
        let code = PageTable::code_table(GIGA_PAGE * 2);
        let code_page_address = base_address + PAGE * HARTS as u64;
        Pager {
            root_pages: [PageTable::root_table(code_page_address); HARTS],
            code,
            base_address,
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
