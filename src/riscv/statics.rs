use crate::config::MAX_HARTS;
use crate::pager::{GIGA_PAGE, PAGE, Pager};
use crate::qemu::Qemu;
use crate::riscv::qemu::RiscvQemu;

// The page table is one page after code start that is
const PAGES_BASE: u64 = 2 * GIGA_PAGE + PAGE;

#[unsafe(link_section = ".page_table")]
#[used]
pub static mut PAGER: Pager<MAX_HARTS> = Pager::new(PAGES_BASE);

pub static CONSOLE: Qemu<RiscvQemu> = Qemu::new(RiscvQemu);
