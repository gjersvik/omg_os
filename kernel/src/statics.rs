use crate::qemu::RiscvQemu;
use omg_os_core::kernel::qemu::Qemu;

pub static QEMU: Qemu<RiscvQemu> = Qemu::new(RiscvQemu);
