use core::{
    fmt::Write,
    sync::atomic::{AtomicBool, Ordering},
};

use spin::Mutex;

pub trait Inner {
    fn put(&mut self, byte: u8);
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

impl<PUT: Inner> Write for Qemu<PUT> {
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
}
