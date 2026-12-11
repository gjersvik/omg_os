use crate::qemu::Qemu;
use crate::riscv::qemu::RiscvQemu;

pub static CONSOLE: Qemu<RiscvQemu> = Qemu::new(RiscvQemu);
