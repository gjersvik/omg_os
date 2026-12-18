//! This module contains QEMU specific hardware and capabilities.
//! That dont really make sense in real hardware

use omg_os_core::kernel::qemu::Inner;

/// The memory address of the SiFive test hardware.
const SIFIVE_TEST: *mut u32 = 0x100000 as *mut u32;

// The first address for the UART registers.
const UART: usize = 0x1000_0000;
const UART_THR: *mut u8 = UART as *mut u8;
const UART_LSR: *mut u8 = (UART + 0x05) as *mut u8;

// Flags
const UART_LSR_THR_EMPTY: u8 = 1 << 5; // the 5 bit

pub struct RiscvQemu;

impl Inner for RiscvQemu {
    fn put(&mut self, byte: u8) {
        unsafe {
            while UART_LSR.read_volatile() & UART_LSR_THR_EMPTY == 0 {}
            UART_THR.write_volatile(byte)
        }
    }

    fn exit(&self, code: u32) -> ! {
        unsafe {
            SIFIVE_TEST.write_volatile(code);
        }
        // This code should be unreachable
        // But it's hold the app so you can attach a debugger.
        // If the impossible happens.
        loop {}
    }
}
