use core::fmt::Write;

pub trait Inner {
    fn put(&mut self, byte: u8);
}

pub struct Qemu<PUT: Inner> {
    put_able: PUT,
}

impl<I: Inner> Qemu<I> {
    pub const fn new(put_able: I) -> Qemu<I> {
        Qemu { put_able }
    }

    pub fn print(&mut self, text: &str) {
        for b in text.bytes() {
            self.put_able.put(b);
        }
    }

    pub fn println(&mut self, text: &str) {
        self.print(text);
        self.print("\r\n");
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
        let mut console = Qemu::new(&mut put_able);

        console.print("Hello World!");

        assert_eq!(&put_able, b"Hello World!")
    }

    #[test]
    fn test_println_hello_world() {
        let mut put_able = Vec::new();
        let mut console = Qemu::new(&mut put_able);

        console.println("Hello World!");

        assert_eq!(&put_able, b"Hello World!\r\n")
    }
}
