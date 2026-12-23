use omg_os_core::config::TIMEBASE_HZ;

pub fn now_nanos() -> i64 {
    // This code is somewhat naive dont handle strange frequencies well.
    const TO_NANO: u64 = 1_000_000_000 / TIMEBASE_HZ;
    const _: () = assert!(TO_NANO > 0, "TIMEBASE_HZ can't be more than 1 billion");

    let t: u64;
    unsafe { core::arch::asm!("rdtime {}", out(reg) t) };
    (t * TO_NANO) as i64
}
