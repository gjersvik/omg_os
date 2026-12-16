use crate::qemu::RiscvQemu;
use omg_os_core::qemu::Qemu;

pub static QEMU: Qemu<RiscvQemu> = Qemu::new(RiscvQemu);

#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => {{
        use core::fmt::Write;
        $crate::statics::QEMU.borrow_console().write_fmt(format_args!($($arg)*)).unwrap();
    }};
}

#[macro_export]
macro_rules! println {
    () => {{ $crate::print!("\n"); }};
    ($($arg:tt)*) => {{ $crate::print!("{}\n", format_args!($($arg)*)); }};
}
