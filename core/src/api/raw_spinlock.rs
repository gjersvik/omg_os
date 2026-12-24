use core::hint::spin_loop;
use core::sync::atomic::{AtomicBool, Ordering};
use embassy_sync::blocking_mutex::raw::{ConstInit, ScopedRawMutex};

pub struct RawSpinlock {
    locked: AtomicBool,
}

impl RawSpinlock {
    pub const fn new() -> Self {
        Self {
            locked: AtomicBool::new(false),
        }
    }
}

impl ConstInit for RawSpinlock {
    const INIT: Self = Self::new();
}

unsafe impl ScopedRawMutex for RawSpinlock {
    fn try_with_lock<R>(&self, f: impl FnOnce() -> R) -> Option<R> {
        // Acquire: ensures all subsequent reads see the previous holder's writes
        while self
            .locked
            .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            return None;
        }
        let result = f();
        // Release: ensures all writes from f() are visible before unlock
        self.locked.store(false, Ordering::Release);
        Some(result)
    }

    fn with_lock<R>(&self, f: impl FnOnce() -> R) -> R {
        // Acquire: ensures all subsequent reads see the previous holder's writes
        while self
            .locked
            .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            spin_loop();
        }
        let result = f();
        // Release: ensures all writes from f() are visible before unlock
        self.locked.store(false, Ordering::Release);
        result
    }

    fn is_locked(&self) -> bool {
        self.locked.load(Ordering::SeqCst)
    }
}
