use core::fmt::Arguments;

use spin::Once;

pub type Writer = fn(args: Arguments<'_>);

pub static WRITER: Once<Writer> = Once::new();

#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => {{
        $crate::api::print::WRITER.wait()(format_args!($($arg)*));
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

#[cfg(test)]
mod tests {
    use core::fmt::Write;
    use std::sync::Mutex;

    use super::*;

    static TEST_WRITER: Mutex<String> = Mutex::new(String::new());

    fn writer(args: Arguments<'_>) {
        let mut str = TEST_WRITER.lock().unwrap();
        str.write_fmt(args).unwrap();
    }

    static INIT: Once = Once::new();

    fn setup() {
        INIT.call_once(|| {
            set_writer(writer);
        });
        TEST_WRITER.lock().unwrap().clear();
    }

    #[test]
    fn test_print_hello_world() {
        setup();

        print!("Hello World!");

        assert_eq!(TEST_WRITER.lock().unwrap().as_str(), "Hello World!")
    }

    #[test]
    fn test_println_hello_world() {
        setup();

        println!("Hello World!");
        assert_eq!(TEST_WRITER.lock().unwrap().as_str(), "Hello World!\n")
    }
}
