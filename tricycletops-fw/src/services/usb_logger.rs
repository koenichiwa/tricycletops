//! USB CDC-ACM transport for defmt logging.

#[cfg(all(target_arch = "arm", target_os = "none"))]
pub mod defmt_sink;

pub use crate::infra::usb_buffer::{
    ChunkReader, LogConsumer, LogProducer, LogQueue, MAX_PACKET_SIZE, PacketAction, QUEUE_SIZE,
    SCRATCH_SIZE,
};

#[cfg(all(target_arch = "arm", target_os = "none"))]
pub use self::defmt_sink::{dropped_frames, take_consumer};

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
use self::defmt_sink::WAKER;

/// Drains buffered defmt frames to the USB host over CDC-ACM.
#[cfg(all(target_arch = "arm", target_os = "none"))]
pub async fn cdc_task<D: Driver<'static>>(
    mut sender: Sender<'static, D>,
    consumer: LogConsumer,
) -> ! {
    let packet_size = (sender.max_packet_size() as usize).min(MAX_PACKET_SIZE);
    let mut reader = ChunkReader::new();

    loop {
        // Wait until USB connection is established/enabled by the host
        sender.wait_connection().await;
        reader.reset();

        loop {
            // Wait until the consumer has data or a ZLP is pending
            poll_fn(|cx| {
                WAKER.register(cx.waker());
                if reader.needs_zlp() {
                    return Poll::Ready(());
                }
                match consumer.read() {
                    Ok(grant) if !grant.is_empty() => Poll::Ready(()),
                    _ => Poll::Pending,
                }
            })
            .await;

            let mut disconnected = false;

            // Drain available packets
            loop {
                match consumer.read() {
                    Ok(grant) => {
                        let (action, consumed) = reader.next_chunk(&grant, packet_size);
                        let write_res = match action {
                            PacketAction::Data(data) => sender.write_packet(data).await,
                            PacketAction::ZeroLengthPacket => sender.write_packet(&[]).await,
                            PacketAction::Empty => Ok(()),
                        };
                        grant.release(consumed);
                        if let Err(EndpointError::Disabled) = write_res {
                            disconnected = true;
                            break;
                        }
                    }
                    Err(_) => match reader.on_empty() {
                        PacketAction::ZeroLengthPacket => {
                            if let Err(EndpointError::Disabled) = sender.write_packet(&[]).await {
                                disconnected = true;
                                break;
                            }
                        }
                        _ => {
                            break;
                        }
                    },
                }
            }

            if disconnected {
                // Drop any unread backlog on disconnect
                while let Ok(grant) = consumer.read() {
                    let len = grant.len();
                    grant.release(len);
                }
                reader.reset();
                break;
            }
        }
    }
}

/// Initializes the USB device and CDC-ACM class for logging.
#[cfg(all(target_arch = "arm", target_os = "none"))]
pub fn init_usb<D: Driver<'static>>(
    driver: D,
) -> (
    UsbDevice<'static, D>,
    Sender<'static, D>,
    LogConsumer,
) {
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
    let consumer = take_consumer().expect("LogConsumer already taken");
    (usb, sender, consumer)
}

/// All-in-one runner that joins USB device task and CDC-ACM logger drain task.
#[cfg(all(target_arch = "arm", target_os = "none"))]
pub async fn run<D: Driver<'static>>(driver: D) -> ! {
    let (mut usb, sender, consumer) = init_usb(driver);
    let usb_fut = usb.run();
    let cdc_fut = cdc_task(sender, consumer);
    match embassy_futures::join::join(usb_fut, cdc_fut).await {}
}

/// Embassy executor task that runs the USB device and CDC-ACM logger.
#[cfg(all(target_arch = "arm", target_os = "none"))]
#[embassy_executor::task]
pub async fn logger_task(driver: crate::bsp::UsbDriver) -> ! {
    run(driver).await
}
