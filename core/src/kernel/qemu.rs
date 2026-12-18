use core::{
    fmt::{Arguments, Error, Write},
    ops::DerefMut,
    sync::atomic::{AtomicBool, Ordering},
};

use spin::Mutex;

const SUCCESS: u32 = 0x5555;
const FAILURE: u32 = 0x3333;

pub trait Inner {
    fn put(&mut self, byte: u8);
    fn exit(&self, code: u32) -> !;
}

pub struct Qemu<I: Inner> {
    inner: Mutex<I>,
    poison: AtomicBool,
}

impl<I: Inner> Qemu<I> {
    pub const fn new(inner: I) -> Qemu<I> {
        Qemu {
            inner: Mutex::new(inner),
            poison: AtomicBool::new(false),
        }
    }

    pub fn print_args(&self, args: Arguments<'_>) {
        let mut inner = self.inner.lock();
        let _ = Console {
            inner: inner.deref_mut(),
            poison: &self.poison,
        }
        .write_fmt(args);
    }

    pub fn quit(&self) -> ! {
        let inner = self.inner.lock();
        inner.exit(SUCCESS)
    }

    pub fn panic(&self, args: Arguments<'_>) -> ! {
        // Poison printing so panic can take over.
        self.poison.store(true, Ordering::Release);
        let mut inner = loop {
            if let Some(inner) = self.inner.try_lock() {
                break inner;
            }

            // If its locked force it open.
            unsafe {
                self.inner.force_unlock();
            }
        };
        let _ = Will {
            inner: inner.deref_mut(),
        }
        .write_fmt(args);
        inner.exit(FAILURE)
    }
}

struct Console<'a, I: Inner> {
    inner: &'a mut I,
    poison: &'a AtomicBool,
}

impl<'a, I: Inner> Write for Console<'a, I> {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        for b in s.bytes() {
            if self.poison.load(Ordering::Acquire) {
                return Err(Error);
            }
            self.inner.put(b);
        }
        Ok(())
    }
}

struct Will<'a, I: Inner> {
    inner: &'a mut I,
}

impl<'a, I: Inner> Write for Will<'a, I> {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        for b in s.bytes() {
            self.inner.put(b);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    extern crate alloc;
    use alloc::vec::Vec;

    impl Inner for &mut Vec<u8> {
        fn put(&mut self, byte: u8) {
            self.push(byte);
        }

        fn exit(&self, code: u32) -> ! {
            panic!("EXIT: {:#X}", code)
        }
    }

    #[test]
    fn test_print_hello_world() {
        let mut put_able = Vec::new();
        let qemu = Qemu::new(&mut put_able);

        qemu.print_args(format_args!("Hello World!"));

        assert_eq!(&put_able, b"Hello World!")
    }

    #[test]
    #[should_panic(expected = "EXIT: 0x5555")]
    fn test_quit() {
        let mut put_able = Vec::new();
        let console = Qemu::new(&mut put_able);

        console.quit();
    }

    #[test]
    #[should_panic(expected = "EXIT: 0x3333")]
    fn test_panic() {
        struct PanicInner {
            bytes: Vec<u8>,
        }

        impl Inner for PanicInner {
            fn put(&mut self, byte: u8) {
                self.bytes.push(byte)
            }

            fn exit(&self, code: u32) -> ! {
                assert_eq!(self.bytes, b"Test panic.");
                panic!("EXIT: {:#X}", code)
            }
        }

        let console = Qemu::new(PanicInner { bytes: Vec::new() });
        console.panic(format_args!("Test panic."))
    }

    #[test]
    fn test_poison() {
        let mut put_able = Vec::new();
        let qemu = Qemu::new(&mut put_able);
        qemu.print_args(format_args!("Hello"));
        qemu.poison.store(true, Ordering::Release);
        qemu.print_args(format_args!(" World!"));
        drop(qemu);

        assert_eq!(&put_able, b"Hello")
    }
}
