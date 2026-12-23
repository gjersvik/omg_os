use core::{
    pin::Pin,
    task::{Context, Poll},
};

use smoltcp::time::{Duration, Instant};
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

pub struct Timeout {
    deadline: Instant,
}

impl Future for Timeout {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        // This implementation is incredible naive. Its a async busy loop.
        // For each call to wait.

        let now = now();
        if self.deadline <= now {
            Poll::Ready(())
        } else {
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

pub fn wait(duration: Duration) -> Timeout {
    let deadline = now() + duration;
    Timeout { deadline }
}

#[cfg(test)]
mod tests {
    use core::{
        sync::atomic::{AtomicI64, Ordering},
        task::Waker,
    };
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

    fn future_done<F: Future>(mut future: Pin<&mut F>) -> bool {
        let waker = Waker::noop();
        let mut cx = Context::from_waker(waker);

        matches!(future.as_mut().poll(&mut cx), Poll::Ready(_))
    }

    #[test]
    fn test_instant() {
        setup();

        TEST_NS.store(42000, Ordering::Relaxed);

        let instant = now();

        assert_eq!(instant, Instant::from_micros_const(42));
    }

    #[test]
    fn test_simple_wait() {
        setup();

        let mut wait_short = Box::pin(wait(Duration::from_secs(1)));
        let mut wait_long = Box::pin(wait(Duration::from_secs(2)));

        // Set timer to one second I hope.
        TEST_NS.store(1_000_000_000, Ordering::Relaxed);

        let results = (
            future_done(wait_short.as_mut()),
            future_done(wait_long.as_mut()),
        );
        assert_eq!(results, (true, false), "Only wait_short should be done");
    }
}
