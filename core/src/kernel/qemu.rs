use core::{
    fmt::{Arguments, Error, Write},
    sync::atomic::{AtomicBool, Ordering},
};

use crate::api::sync::RawSpinlock;

const SUCCESS: u32 = 0x5555;
const FAILURE: u32 = 0x3333;

pub trait Inner {
    fn put(&self, byte: u8);
    fn exit(&self, code: u32) -> !;
}

pub struct Qemu<I: Inner> {
    inner: I,
    line_lock: RawSpinlock,
    poison: AtomicBool,
}

impl<I: Inner> Qemu<I> {
    pub const fn new(inner: I) -> Qemu<I> {
        Qemu {
            inner,
            line_lock: RawSpinlock::new(),
            poison: AtomicBool::new(false),
        }
    }

    pub fn print_args(&self, args: Arguments<'_>) {
        self.line_lock.lock();
        let _ = Console {
            inner: &self.inner,
            poison: &self.poison,
        }
        .write_fmt(args);
        self.line_lock.unlock();
    }

    pub fn quit(&self) -> ! {
        self.inner.exit(SUCCESS)
    }

    pub fn panic(&self, args: Arguments<'_>) -> ! {
        // Poison printing so panic can take over.
        self.poison.store(true, Ordering::Release);

        // I am ignoring the lock. If we clobber we clobber.

        let _ = Will { inner: &self.inner }.write_fmt(args);
        self.inner.exit(FAILURE)
    }
}

struct Console<'a, I: Inner> {
    inner: &'a I,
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
    inner: &'a I,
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
    use core::mem;
    use std::sync::Mutex;

    use super::*;
    extern crate alloc;
    use alloc::vec::Vec;

    struct TestInner {
        bytes: Mutex<Vec<u8>>,
    }

    impl TestInner {
        fn new() -> Self {
            TestInner {
                bytes: Mutex::new(Vec::new()),
            }
        }

        fn take(&self) -> Vec<u8> {
            mem::take(&mut self.bytes.lock().unwrap())
        }
    }

    impl Inner for &TestInner {
        fn put(&self, byte: u8) {
            self.bytes.lock().unwrap().push(byte);
        }

        fn exit(&self, code: u32) -> ! {
            let bytes = self.take();
            let text = str::from_utf8(&bytes).expect("Invalid UTF-8");
            panic!("EXIT: {:#X} with {}", code, text)
        }
    }

    #[test]
    fn test_print_hello_world() {
        let put_able = TestInner::new();
        let qemu = Qemu::new(&put_able);

        qemu.print_args(format_args!("Hello World!"));

        assert_eq!(put_able.take(), b"Hello World!")
    }

    #[test]
    #[should_panic(expected = "EXIT: 0x5555 with")]
    fn test_quit() {
        let put_able = TestInner::new();
        let console = Qemu::new(&put_able);

        console.quit();
    }

    #[test]
    #[should_panic(expected = "EXIT: 0x3333 with Test panic.")]
    fn test_panic() {
        let inner = TestInner::new();
        let console = Qemu::new(&inner);
        console.panic(format_args!("Test panic."))
    }

    #[test]
    fn test_poison() {
        let put_able = TestInner::new();
        let qemu = Qemu::new(&put_able);
        qemu.print_args(format_args!("Hello"));
        qemu.poison.store(true, Ordering::Release);
        qemu.print_args(format_args!(" World!"));
        drop(qemu);

        assert_eq!(&put_able.take(), b"Hello")
    }
}
