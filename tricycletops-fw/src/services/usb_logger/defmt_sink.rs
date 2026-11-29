//! Defmt global logger implementation, critical sections, and waker synchronization.

use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicBool, Ordering};
use embassy_sync::waitqueue::AtomicWaker;

use super::buffer::Controller;

pub static WAKER: AtomicWaker = AtomicWaker::new();

pub struct UsbLogger {
    pub taken: AtomicBool,
    pub restore: UnsafeCell<critical_section::RestoreState>,
    pub encoder: UnsafeCell<defmt::Encoder>,
    pub controller: UnsafeCell<Controller>,
}

// SAFETY: Access to the internal `UnsafeCell` fields (`restore`, `encoder`, `controller`) is
// strictly synchronized via critical sections (disabling interrupts) and guarded by the `taken`
// atomic flag to prevent concurrent or reentrant access across execution contexts.
unsafe impl Sync for UsbLogger {}

pub static LOGGER: UsbLogger = UsbLogger::new();

impl UsbLogger {
    pub const fn new() -> Self {
        Self {
            taken: AtomicBool::new(false),
            restore: UnsafeCell::new(critical_section::RestoreState::invalid()),
            encoder: UnsafeCell::new(defmt::Encoder::new()),
            controller: UnsafeCell::new(Controller::new()),
        }
    }

    fn acquire(&self) {
        // SAFETY: `critical_section::acquire()` disables interrupts to enter a critical section,
        // returning the previous interrupt state to be restored on release.
        let restore = unsafe { critical_section::acquire() };

        if self.taken.load(Ordering::Relaxed) {
            panic!("defmt logger taken reentrantly");
        }

        self.taken.store(true, Ordering::Relaxed);

        // SAFETY: We have entered a critical section and verified `self.taken` was false.
        // Exclusive access to `restore`, `encoder`, and `controller` is guaranteed until `release`.
        unsafe {
            self.restore.get().write(restore);
            let encoder = &mut *self.encoder.get();
            let controller = &mut *self.controller.get();
            encoder.start_frame(|bytes| {
                if controller.write(bytes) {
                    WAKER.wake();
                }
            });
        }
    }

    // SAFETY: The caller must ensure that `acquire()` has been called before `write()`,
    // establishing a critical section and exclusive mutable access to the encoder and controller.
    unsafe fn write(&self, bytes: &[u8]) {
        // SAFETY: Exclusive access is guaranteed by the critical section established by `acquire()`.
        let encoder = unsafe { &mut *self.encoder.get() };
        let controller = unsafe { &mut *self.controller.get() };
        encoder.write(bytes, |b| {
            if controller.write(b) {
                WAKER.wake();
            }
        });
    }

    // SAFETY: The caller must ensure that `acquire()` was called prior to `release()` and that the
    // critical section is still active.
    unsafe fn release(&self) {
        if !self.taken.load(Ordering::Relaxed) {
            panic!("defmt release outside of critical section");
        }

        // SAFETY: We hold exclusive access via the critical section and `self.taken`. We finalize the
        // frame, read back the restore state, reset `self.taken`, and release the critical section.
        unsafe {
            let encoder = &mut *self.encoder.get();
            let controller = &mut *self.controller.get();
            encoder.end_frame(|bytes| {
                if controller.write(bytes) {
                    WAKER.wake();
                }
            });

            if controller.on_frame_end() {
                WAKER.wake();
            }

            let restore = self.restore.get().read();
            self.taken.store(false, Ordering::Relaxed);
            critical_section::release(restore);
        }
    }

    // SAFETY: The caller must ensure that calling `flush()` does not violate aliasing rules
    // or is done within a synchronized context.
    unsafe fn flush(&self) {
        // SAFETY: Mutable access to controller to trigger frame flushing on demand.
        unsafe {
            let controller = &mut *self.controller.get();
            if controller.on_frame_end() {
                WAKER.wake();
            }
        }
    }
}

impl Default for UsbLogger {
    fn default() -> Self {
        Self::new()
    }
}

#[defmt::global_logger]
struct UsbDefmtLogger;

// SAFETY: `UsbDefmtLogger` satisfies defmt's global logger contract by routing calls to `LOGGER`,
// which manages reentrancy checks and critical section synchronization.
unsafe impl defmt::Logger for UsbDefmtLogger {
    fn acquire() {
        LOGGER.acquire();
    }

    // SAFETY: Delegates to `LOGGER.flush()` satisfying `defmt::Logger::flush` contract.
    unsafe fn flush() {
        // SAFETY: Permitted by `defmt::Logger::flush` contract.
        unsafe { LOGGER.flush() };
    }

    // SAFETY: Delegates to `LOGGER.release()`, restoring the critical section entered in `acquire()`.
    unsafe fn release() {
        // SAFETY: Permitted by `defmt::Logger::release` contract following `acquire()`.
        unsafe { LOGGER.release() };
    }

    // SAFETY: Delegates to `LOGGER.write()`, valid between `acquire()` and `release()` in a critical section.
    unsafe fn write(bytes: &[u8]) {
        // SAFETY: Permitted by `defmt::Logger::write` contract between `acquire()` and `release()`.
        unsafe { LOGGER.write(bytes) };
    }
}
