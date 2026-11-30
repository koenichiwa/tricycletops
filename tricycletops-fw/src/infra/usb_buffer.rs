//! USB log transport queue management, staging, and packet framing.

pub const QUEUE_SIZE: usize = 4096;
pub const SCRATCH_SIZE: usize = 512;
pub const MAX_PACKET_SIZE: usize = 64;

pub type LogQueue = bbqueue::nicknames::Jerk<QUEUE_SIZE>;
pub type LogProducer = bbqueue::prod_cons::stream::StreamProducer<&'static LogQueue>;
pub type LogConsumer = bbqueue::prod_cons::stream::StreamConsumer<&'static LogQueue>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommitError {
    ScratchOverflow,
    QueueFull,
}

pub struct ScratchBuffer {
    buf: [u8; SCRATCH_SIZE],
    len: usize,
    overflow: bool,
}

impl ScratchBuffer {
    pub const fn new() -> Self {
        Self {
            buf: [0u8; SCRATCH_SIZE],
            len: 0,
            overflow: false,
        }
    }

    pub fn write(&mut self, data: &[u8]) {
        if self.overflow {
            return;
        }
        if self.len.saturating_add(data.len()) > SCRATCH_SIZE {
            self.overflow = true;
            return;
        }
        self.buf[self.len..self.len + data.len()].copy_from_slice(data);
        self.len += data.len();
    }

    pub fn is_overflow(&self) -> bool {
        self.overflow
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn as_slice(&self) -> &[u8] {
        &self.buf[..self.len]
    }

    pub fn reset(&mut self) {
        self.len = 0;
        self.overflow = false;
    }

    pub fn commit_to<Q: bbqueue::traits::bbqhdl::BbqHandle>(
        &mut self,
        producer: &bbqueue::prod_cons::stream::StreamProducer<Q>,
    ) -> Result<usize, CommitError> {
        if self.overflow {
            self.reset();
            return Err(CommitError::ScratchOverflow);
        }
        if self.len == 0 {
            return Ok(0);
        }
        match producer.grant_exact(self.len) {
            Ok(mut grant) => {
                grant[..self.len].copy_from_slice(&self.buf[..self.len]);
                grant.commit(self.len);
                let committed = self.len;
                self.reset();
                Ok(committed)
            }
            Err(_) => {
                self.reset();
                Err(CommitError::QueueFull)
            }
        }
    }
}

impl Default for ScratchBuffer {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacketAction<'a> {
    Data(&'a [u8]),
    ZeroLengthPacket,
    Empty,
}

#[derive(Debug, Default)]
pub struct ChunkReader {
    needs_zlp: bool,
}

impl ChunkReader {
    pub const fn new() -> Self {
        Self { needs_zlp: false }
    }

    pub fn reset(&mut self) {
        self.needs_zlp = false;
    }

    pub fn needs_zlp(&self) -> bool {
        self.needs_zlp
    }

    pub fn next_chunk<'a>(
        &mut self,
        available: &'a [u8],
        max_packet_size: usize,
    ) -> (PacketAction<'a>, usize) {
        if available.is_empty() {
            if self.needs_zlp {
                self.needs_zlp = false;
                (PacketAction::ZeroLengthPacket, 0)
            } else {
                (PacketAction::Empty, 0)
            }
        } else {
            let len = available.len().min(max_packet_size);
            self.needs_zlp = len == max_packet_size;
            (PacketAction::Data(&available[..len]), len)
        }
    }

    pub fn on_empty(&mut self) -> PacketAction<'static> {
        if self.needs_zlp {
            self.needs_zlp = false;
            PacketAction::ZeroLengthPacket
        } else {
            PacketAction::Empty
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_scratch_buffer_atomic_commit() {
        let queue: bbqueue::nicknames::Jerk<QUEUE_SIZE> = bbqueue::nicknames::Jerk::new();
        let producer = queue.stream_producer();
        let consumer = queue.stream_consumer();

        let mut scratch = ScratchBuffer::new();
        let payload = [0x42u8; 100];
        scratch.write(&payload);
        assert_eq!(scratch.len(), 100);

        let res = scratch.commit_to(&producer);
        assert_eq!(res, Ok(100));
        assert_eq!(scratch.len(), 0);

        let grant = consumer.read().expect("readable bytes in queue");
        assert_eq!(grant.len(), 100);
        assert_eq!(&grant[..], &payload);
        grant.release(100);
    }

    #[test]
    fn test_scratch_buffer_drop_on_overflow() {
        let queue: bbqueue::nicknames::Jerk<QUEUE_SIZE> = bbqueue::nicknames::Jerk::new();
        let producer = queue.stream_producer();
        let consumer = queue.stream_consumer();

        let mut scratch = ScratchBuffer::new();
        let chunk = [0xaau8; 256];
        scratch.write(&chunk);
        scratch.write(&chunk);
        // At 512 bytes, fits exactly. Writing 1 more byte causes overflow.
        scratch.write(&[0xbb]);
        assert!(scratch.is_overflow());

        let res = scratch.commit_to(&producer);
        assert_eq!(res, Err(CommitError::ScratchOverflow));
        assert!(!scratch.is_overflow());
        assert_eq!(scratch.len(), 0);

        // Queue remains pristine with zero bytes committed
        assert!(consumer.read().is_err());

        // Subsequent valid frame succeeds
        scratch.write(&[1, 2, 3]);
        assert_eq!(scratch.commit_to(&producer), Ok(3));
        let grant = consumer.read().expect("readable bytes in queue");
        assert_eq!(&grant[..], &[1, 2, 3]);
        grant.release(3);
    }

    #[test]
    fn test_scratch_buffer_drop_on_queue_saturation() {
        // Small buffer to easily simulate queue saturation
        let queue: bbqueue::nicknames::Jerk<128> = bbqueue::nicknames::Jerk::new();
        let producer = queue.stream_producer();
        let consumer = queue.stream_consumer();

        // Fill 100 bytes of 128
        let mut scratch = ScratchBuffer::new();
        scratch.write(&[0x11u8; 100]);
        assert_eq!(scratch.commit_to(&producer), Ok(100));

        // Attempt to commit 50 bytes when only 28 bytes remain
        scratch.write(&[0x22u8; 50]);
        let res = scratch.commit_to(&producer);
        assert_eq!(res, Err(CommitError::QueueFull));
        assert_eq!(scratch.len(), 0);

        // Queue still only contains the original 100 bytes intact
        let grant = consumer.read().expect("readable bytes in queue");
        assert_eq!(grant.len(), 100);
        assert_eq!(&grant[..], &[0x11u8; 100]);
        grant.release(100);

        // Now queue has space, next frame succeeds
        scratch.write(&[0x33u8; 50]);
        assert_eq!(scratch.commit_to(&producer), Ok(50));
        let grant = consumer.read().expect("readable bytes in queue");
        assert_eq!(grant.len(), 50);
        assert_eq!(&grant[..], &[0x33u8; 50]);
        grant.release(50);
    }

    #[test]
    fn test_chunk_reader_short_packet_no_zlp() {
        let mut reader = ChunkReader::new();
        let payload = [0x55u8; 30];

        let (action, consumed) = reader.next_chunk(&payload, MAX_PACKET_SIZE);
        assert_eq!(action, PacketAction::Data(&payload));
        assert_eq!(consumed, 30);
        assert!(!reader.needs_zlp());

        // When queue drained, on_empty returns Empty (no ZLP)
        assert_eq!(reader.on_empty(), PacketAction::Empty);
    }

    #[test]
    fn test_chunk_reader_exact_max_packet_emits_zlp() {
        let mut reader = ChunkReader::new();
        let payload = [0x77u8; MAX_PACKET_SIZE];

        let (action, consumed) = reader.next_chunk(&payload, MAX_PACKET_SIZE);
        assert_eq!(action, PacketAction::Data(&payload));
        assert_eq!(consumed, MAX_PACKET_SIZE);
        assert!(reader.needs_zlp());

        // Queue is drained: emits ZLP
        assert_eq!(reader.on_empty(), PacketAction::ZeroLengthPacket);
        assert!(!reader.needs_zlp());

        // Next empty check returns Empty
        assert_eq!(reader.on_empty(), PacketAction::Empty);
    }

    #[test]
    fn test_chunk_reader_multi_chunk_short_tail_no_zlp() {
        let mut reader = ChunkReader::new();
        // 150 bytes: 64 + 64 + 22
        let payload = [0x88u8; 150];

        let (action1, consumed1) = reader.next_chunk(&payload, MAX_PACKET_SIZE);
        assert_eq!(action1, PacketAction::Data(&payload[..64]));
        assert_eq!(consumed1, 64);
        assert!(reader.needs_zlp());

        let (action2, consumed2) = reader.next_chunk(&payload[64..], MAX_PACKET_SIZE);
        assert_eq!(action2, PacketAction::Data(&payload[64..128]));
        assert_eq!(consumed2, 64);
        assert!(reader.needs_zlp());

        let (action3, consumed3) = reader.next_chunk(&payload[128..], MAX_PACKET_SIZE);
        assert_eq!(action3, PacketAction::Data(&payload[128..150]));
        assert_eq!(consumed3, 22);
        assert!(!reader.needs_zlp());

        // Queue drained: no ZLP because tail was 22 bytes (< 64)
        assert_eq!(reader.on_empty(), PacketAction::Empty);
    }

    #[test]
    fn test_chunk_reader_multi_chunk_boundary_emits_zlp() {
        let mut reader = ChunkReader::new();
        // 128 bytes: exactly 64 + 64
        let payload = [0x99u8; 128];

        let (action1, consumed1) = reader.next_chunk(&payload, MAX_PACKET_SIZE);
        assert_eq!(action1, PacketAction::Data(&payload[..64]));
        assert_eq!(consumed1, 64);
        assert!(reader.needs_zlp());

        let (action2, consumed2) = reader.next_chunk(&payload[64..], MAX_PACKET_SIZE);
        assert_eq!(action2, PacketAction::Data(&payload[64..128]));
        assert_eq!(consumed2, 64);
        assert!(reader.needs_zlp());

        // Queue drained after exact 64 boundary: emits ZLP
        assert_eq!(reader.on_empty(), PacketAction::ZeroLengthPacket);
        assert!(!reader.needs_zlp());
        assert_eq!(reader.on_empty(), PacketAction::Empty);
    }

    #[test]
    fn test_chunk_reader_disconnect_reset() {
        let mut reader = ChunkReader::new();
        let payload = [0xaau8; MAX_PACKET_SIZE];

        let _ = reader.next_chunk(&payload, MAX_PACKET_SIZE);
        assert!(reader.needs_zlp());

        // USB disconnect occurs
        reader.reset();
        assert!(!reader.needs_zlp());
        assert_eq!(reader.on_empty(), PacketAction::Empty);
    }
}
