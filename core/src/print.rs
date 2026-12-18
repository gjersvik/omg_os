use core::fmt::Arguments;

use spin::Once;

pub type Writer = fn(args: Arguments<'_>);

pub static WRITER: Once<Writer> = Once::new();

#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => {{
        $crate::print::WRITER.wait()(format_args!($($arg)*));
    }};
}

#[macro_export]
macro_rules! println {
    () => {{ $crate::print!("\n"); }};
    ($($arg:tt)*) => {{ $crate::print!("{}\n", format_args!($($arg)*)); }};
}

pub fn set_writer(writer: Writer) {
    WRITER.call_once(|| writer);
}
