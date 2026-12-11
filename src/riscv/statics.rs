use crate::qemu::Qemu;
use crate::riscv::qemu::RiscvQemu;

pub static QEMU: Qemu<RiscvQemu> = Qemu::new(RiscvQemu);

#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => {{
        use core::fmt::Write;
        $crate::riscv::statics::QEMU.borrow_console().write_fmt(format_args!($($arg)*)).unwrap();
    }};
}

#[macro_export]
macro_rules! println {
    () => {{ $crate::print!("\n"); }};
    ($($arg:tt)*) => {{ $crate::print!("{}\n", format_args!($($arg)*)); }};
}
