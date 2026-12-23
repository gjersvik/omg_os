use smoltcp::time::Instant;
use spin::Once;

static INSTANT_SOURCE_NS: Once<fn() -> i64> = Once::new();

/// Register callback to get current instant time.
///
/// Time since boot in nanoseconds.
///
/// At whatever precision the hardware can provide.
/// QEMU Virt minimum is 100 ns
pub fn set_instant_source_ns(source: fn() -> i64) {
    INSTANT_SOURCE_NS.call_once(|| source);
}

pub fn now() -> Instant {
    Instant::from_micros_const(INSTANT_SOURCE_NS.wait()() / 1000)
}

#[cfg(test)]
mod tests {
    use core::sync::atomic::{AtomicI64, Ordering};
    use std::sync::Once;

    use super::*;

    static TEST_NS: AtomicI64 = AtomicI64::new(0);

    fn instant() -> i64 {
        TEST_NS.load(Ordering::Relaxed)
    }

    static INIT: Once = Once::new();

    fn setup() {
        INIT.call_once(|| {
            set_instant_source_ns(instant);
        });
        TEST_NS.store(0, Ordering::Relaxed);
    }

    #[test]
    fn test_instant() {
        setup();

        TEST_NS.store(42000, Ordering::Relaxed);

        let instant = now();

        assert_eq!(instant, Instant::from_micros_const(42));
    }
}
