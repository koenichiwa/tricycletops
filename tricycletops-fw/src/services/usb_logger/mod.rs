//! USB CDC-ACM transport for defmt logging.

pub mod buffer;

#[cfg(all(target_arch = "arm", target_os = "none"))]
pub mod defmt_sink;

pub use buffer::{BUFFER_SIZE, Chunk, Controller, LogBuffer, MAX_PACKET_SIZE};

#[cfg(all(target_arch = "arm", target_os = "none"))]
use {
    core::future::poll_fn,
    core::task::Poll,
    embassy_usb::class::cdc_acm::device::{CdcAcmClass, Config as CdcAcmConfig, Sender, State},
    embassy_usb::driver::{Driver, EndpointError},
    embassy_usb::{Builder, Config, UsbDevice},
    static_cell::StaticCell,
};

#[cfg(all(target_arch = "arm", target_os = "none"))]
use self::defmt_sink::{LOGGER, WAKER};

/// Drains buffered defmt frames to the USB host over CDC-ACM.
#[cfg(all(target_arch = "arm", target_os = "none"))]
pub async fn cdc_task<D: Driver<'static>>(mut sender: Sender<'static, D>) -> ! {
    let packet_size = (sender.max_packet_size() as usize).min(MAX_PACKET_SIZE);

    loop {
        // Wait until USB connection is established/enabled by the host
        sender.wait_connection().await;

        let mut read_cursor = 0;
        loop {
            // Wait until a buffer has pending data to flush
            poll_fn(|cx| {
                critical_section::with(|_cs| {
                    WAKER.register(cx.waker());
                    // SAFETY: Accessing controller inside `critical_section::with` guarantees
                    // mutual exclusion against `UsbLogger`'s acquire/write/release.
                    let controller = unsafe { &*LOGGER.controller.get() };
                    if controller.is_flush_pending() {
                        Poll::Ready(())
                    } else {
                        Poll::Pending
                    }
                })
            })
            .await;

            // Drain the pending buffer in chunks matching endpoint max packet size
            let mut was_max_packet = false;
            let mut disconnected = false;

            loop {
                let chunk = critical_section::with(|_cs| {
                    // SAFETY: Mutable access to controller inside `critical_section::with` guarantees
                    // mutual exclusion against logger interrupt/thread contexts.
                    let controller = unsafe { &mut *LOGGER.controller.get() };
                    controller.get_chunk(&mut read_cursor, packet_size)
                });

                if chunk.len > 0 {
                    was_max_packet = chunk.len == packet_size;
                    if let Err(EndpointError::Disabled) =
                        sender.write_packet(&chunk.data[..chunk.len]).await
                    {
                        disconnected = true;
                        break;
                    }
                }

                if chunk.done {
                    if was_max_packet
                        && let Err(EndpointError::Disabled) = sender.write_packet(&[]).await
                    {
                        disconnected = true;
                        break;
                    }
                    read_cursor = 0;
                    break;
                }
            }

            if disconnected {
                critical_section::with(|_cs| {
                    // SAFETY: Mutable access inside `critical_section::with` guarantees mutual exclusion
                    // while clearing pending buffers on USB disconnect.
                    let controller = unsafe { &mut *LOGGER.controller.get() };
                    controller.reset_on_disconnect();
                });
                break;
            }
        }
    }
}

/// Initializes the USB device and CDC-ACM class for logging.
#[cfg(all(target_arch = "arm", target_os = "none"))]
pub fn init_usb<D: Driver<'static>>(driver: D) -> (UsbDevice<'static, D>, Sender<'static, D>) {
    let mut config = Config::new(0xc0de, 0xcafe);
    config.manufacturer = Some("Tricycletops");
    config.product = Some("Tricycletops Defmt Logger");
    config.serial_number = Some("defmt");
    config.max_power = 100;
    config.max_packet_size_0 = 64;

    static CONFIG_DESCRIPTOR: StaticCell<[u8; 256]> = StaticCell::new();
    static BOS_DESCRIPTOR: StaticCell<[u8; 256]> = StaticCell::new();
    static MSOS_DESCRIPTOR: StaticCell<[u8; 256]> = StaticCell::new();
    static CONTROL_BUF: StaticCell<[u8; 64]> = StaticCell::new();
    static STATE: StaticCell<State> = StaticCell::new();

    let mut builder = Builder::new(
        driver,
        config,
        CONFIG_DESCRIPTOR.init([0; 256]),
        BOS_DESCRIPTOR.init([0; 256]),
        MSOS_DESCRIPTOR.init([0; 256]),
        CONTROL_BUF.init([0; 64]),
    );

    let state = STATE.init(State::new());
    let class = CdcAcmClass::new(&mut builder, state, CdcAcmConfig::default());
    let (sender, _) = class.split();

    let usb = builder.build();
    (usb, sender)
}

/// All-in-one runner that joins USB device task and CDC-ACM logger drain task.
#[cfg(all(target_arch = "arm", target_os = "none"))]
pub async fn run<D: Driver<'static>>(driver: D) -> ! {
    let (mut usb, sender) = init_usb(driver);
    let usb_fut = usb.run();
    let cdc_fut = cdc_task(sender);
    match embassy_futures::join::join(usb_fut, cdc_fut).await {}
}

/// Embassy executor task that runs the USB device and CDC-ACM logger.
#[cfg(all(target_arch = "arm", target_os = "none"))]
#[embassy_executor::task]
pub async fn logger_task(driver: crate::bsp::UsbDriver) -> ! {
    run(driver).await
}
