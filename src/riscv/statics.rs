use crate::config::MAX_HARTS;
use crate::pager::{GIGA_PAGE, PAGE, Pager};

// The page table is one page after code start that is
const PAGES_BASE: u64 = 2 * GIGA_PAGE + PAGE;

#[allow(dead_code)]
pub static PAGER: Pager<MAX_HARTS> = Pager::new(PAGES_BASE);
