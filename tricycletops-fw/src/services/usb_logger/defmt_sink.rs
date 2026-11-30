//! Defmt global logger implementation, critical sections, and waker synchronization.

use core::cell::RefCell;
use critical_section::Mutex;
use embassy_sync::waitqueue::AtomicWaker;
use portable_atomic::{AtomicBool, AtomicU32, Ordering};

use crate::infra::usb_buffer::{LogConsumer, LogProducer, LogQueue, ScratchBuffer};

pub static WAKER: AtomicWaker = AtomicWaker::new();
static DROPPED_FRAMES: AtomicU32 = AtomicU32::new(0);
static QUEUE: LogQueue = LogQueue::new();
static CONSUMER_TAKEN: AtomicBool = AtomicBool::new(false);

struct LoggerInner {
    encoder: defmt::Encoder,
    scratch: ScratchBuffer,
    producer: LogProducer,
}

static LOGGER_STATE: Mutex<RefCell<Option<LoggerInner>>> = Mutex::new(RefCell::new(None));
static RESTORE_STATE: Mutex<RefCell<Option<critical_section::RestoreState>>> =
    Mutex::new(RefCell::new(None));

/// Returns the total count of dropped frames accumulated since system boot.
pub fn dropped_frames() -> u32 {
    DROPPED_FRAMES.load(Ordering::Relaxed)
}

/// Claims the single-consumer handle for draining the USB log queue.
/// Returns `Some(LogConsumer)` on the first invocation, or `None` if already taken.
pub fn take_consumer() -> Option<LogConsumer> {
    if CONSUMER_TAKEN.swap(true, Ordering::Relaxed) {
        None
    } else {
        Some(QUEUE.stream_consumer())
    }
}

fn acquire() {
    let restore = unsafe { critical_section::acquire() };

    critical_section::with(|cs| {
        let mut restore_slot = RESTORE_STATE.borrow_ref_mut(cs);
        if restore_slot.is_some() {
            panic!("defmt logger taken reentrantly");
        }
        *restore_slot = Some(restore);

        let mut logger_slot = LOGGER_STATE.borrow_ref_mut(cs);
        let inner = logger_slot.get_or_insert_with(|| LoggerInner {
            encoder: defmt::Encoder::new(),
            scratch: ScratchBuffer::new(),
            producer: QUEUE.stream_producer(),
        });

        let LoggerInner {
            encoder,
            scratch,
            producer: _,
        } = inner;

        encoder.start_frame(|bytes| {
            scratch.write(bytes);
        });
    });
}

unsafe fn write(bytes: &[u8]) {
    critical_section::with(|cs| {
        let mut logger_slot = LOGGER_STATE.borrow_ref_mut(cs);
        if let Some(LoggerInner {
            encoder,
            scratch,
            producer: _,
        }) = logger_slot.as_mut()
        {
            encoder.write(bytes, |b| {
                scratch.write(b);
            });
        }
    });
}

unsafe fn release() {
    let restore = critical_section::with(|cs| {
        let mut logger_slot = LOGGER_STATE.borrow_ref_mut(cs);
        if let Some(LoggerInner {
            encoder,
            scratch,
            producer,
        }) = logger_slot.as_mut()
        {
            encoder.end_frame(|bytes| {
                scratch.write(bytes);
            });

            match scratch.commit_to(producer) {
                Ok(n) if n > 0 => {
                    WAKER.wake();
                }
                Ok(_) => {}
                Err(_) => {
                    DROPPED_FRAMES.fetch_add(1, Ordering::Relaxed);
                }
            }
        }

        let mut restore_slot = RESTORE_STATE.borrow_ref_mut(cs);
        restore_slot
            .take()
            .expect("defmt release outside of critical section")
    });

    unsafe { critical_section::release(restore) };
}

unsafe fn flush() {
    WAKER.wake();
}

#[defmt::global_logger]
struct UsbDefmtLogger;

// SAFETY: `UsbDefmtLogger` routes defmt callbacks to safe critical section routines.
unsafe impl defmt::Logger for UsbDefmtLogger {
    fn acquire() {
        acquire();
    }

    unsafe fn flush() {
        unsafe { flush() };
    }

    unsafe fn release() {
        unsafe { release() };
    }

    unsafe fn write(bytes: &[u8]) {
        unsafe { write(bytes) };
    }
}
