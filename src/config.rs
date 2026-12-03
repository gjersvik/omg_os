use crate::pager::{gigabytes, megabytes};

/// The minimum memory supported by this build kernel.
///
/// Must be big enough to store the code and static data. Plus 4 MiB for stack and heap.
/// Must be a multiple of 2 MiB
pub const MINIMUM_MEMORY: u64 = megabytes(64);

/// The maximum memory to build support for.
///
/// The actual available memory will be checked at boot. This is just the maximum to allocate support for.
/// Any extra memory will be ignored. If the system have 2 GiB and this is set to 1 GiB.
/// Only the first half will be used.
///
/// Must be multiple of 2 MiB
///
/// This cost about 4.5KiB per GiB. Unless memory if extremely tight it makes sense to put on a GiB multiple.
pub const MAXIMUM_MEMORY: u64 = gigabytes(1);

/// The maximum cores/harts to support.
///
/// Need at lest one.
///
/// Extra cores not found on the hardware waste about 8KiB of memory.
pub const MAX_HARTS: usize = 4;
