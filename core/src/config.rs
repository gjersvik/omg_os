/// The number of harts (cores) we have.
///
/// If you guess to high you waste memory.
///
/// DO NOT GUESS TO LOW!!!!
/// Extra cores stack will overlap with the heap. Creating havoc.
pub const HARTS: usize = 4;

/// Sets the size of each hart stack space.
///
/// THERE IS NO STACK PROTECTION
/// So if one hart go over it will start to override another stack. Creating havoc.
pub const STACK_SIZE: usize = 64 * 1024; // 32kb

/// The clock frequency of the underlying hardware clock
///
/// Current value is right for QEMU Virt
///
/// Can't me more than 1_000_000_000; Aka no better than ns precision is supported
pub const TIMEBASE_HZ: u64 = 10_000_000;

/// TcpBuffer size
pub const TCP_BUFFER: usize = 16 * 1024;
