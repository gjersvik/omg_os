use core::{
    pin::Pin,
    sync::atomic::{AtomicI64, Ordering},
    task::{Context, Poll},
};

use smoltcp::time::{Duration, Instant};

use crate::api::vtable;

pub fn now() -> Instant {
    let fake = FAKE_NOW.load(Ordering::SeqCst);
    if fake >= 0 {
        Instant::from_micros_const(fake / 1000)
    } else {
        Instant::from_micros_const(vtable::since_boot_ns() / 1000)
    }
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

static FAKE_NOW: AtomicI64 = AtomicI64::new(-1);

#[cfg(test)]
mod tests {
    use core::task::Waker;

    use super::*;

    fn future_done<F: Future>(mut future: Pin<&mut F>) -> bool {
        let waker = Waker::noop();
        let mut cx = Context::from_waker(waker);

        matches!(future.as_mut().poll(&mut cx), Poll::Ready(_))
    }

    #[test]
    fn test_instant() {
        FAKE_NOW.store(42000, Ordering::SeqCst);

        let instant = now();

        assert_eq!(instant, Instant::from_micros_const(42));
    }

    #[test]
    fn test_simple_wait() {
        FAKE_NOW.store(0, Ordering::SeqCst);

        let mut wait_short = Box::pin(wait(Duration::from_secs(1)));
        let mut wait_long = Box::pin(wait(Duration::from_secs(2)));

        // Set timer to one second I hope.
        FAKE_NOW.store(1_000_000_000, Ordering::SeqCst);

        let results = (
            future_done(wait_short.as_mut()),
            future_done(wait_long.as_mut()),
        );
        assert_eq!(results, (true, false), "Only wait_short should be done");
    }
}
