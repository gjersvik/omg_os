use core::{
    fmt::Write,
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

    pub fn print(&self, text: &str) {
        self.print_inner(&[text]);
    }

    pub fn println(&self, text: &str) {
        self.print_inner(&[text, "\r\n"]);
    }

    pub fn quit(&self) -> ! {
        let inner = self.inner.lock();
        inner.exit(SUCCESS)
    }

    pub fn panic(&self, error: &str) -> ! {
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
        for b in error.bytes() {
            inner.put(b);
        }
        inner.exit(FAILURE)
    }

    fn print_inner(&self, texts: &[&str]) {
        let mut inner = self.inner.lock();
        for text in texts {
            for b in text.bytes() {
                if self.poison.load(Ordering::Acquire) {
                    return;
                }
                inner.put(b);
            }
        }
    }
}

impl<PUT: Inner> Write for &Qemu<PUT> {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        self.print(s);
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
        let console = Qemu::new(&mut put_able);

        console.print("Hello World!");

        assert_eq!(&put_able, b"Hello World!")
    }

    #[test]
    fn test_println_hello_world() {
        let mut put_able = Vec::new();
        let console = Qemu::new(&mut put_able);

        console.println("Hello World!");

        assert_eq!(&put_able, b"Hello World!\r\n")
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
        console.panic("Test panic.");
    }

    #[test]
    fn test_poison() {
        let mut put_able = Vec::new();
        let console = Qemu::new(&mut put_able);
        console.print("Hello");
        console.poison.store(true, Ordering::Release);
        console.print(" World!");

        assert_eq!(&put_able, b"Hello")
    }
}
