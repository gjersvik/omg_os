use crate::config::MAX_HARTS;
use crate::pager::Pager;

#[allow(dead_code)]
pub static PAGER: Pager<MAX_HARTS> = Pager::new();
