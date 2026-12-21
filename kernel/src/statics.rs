use crate::{qemu::RiscvQemu, scheduler::Executor};
use omg_os_core::kernel::qemu::Qemu;
use spin::LazyLock;

pub static QEMU: Qemu<RiscvQemu> = Qemu::new(RiscvQemu);

pub static EXECUTOR: LazyLock<Executor> = LazyLock::new(|| Executor::new());
