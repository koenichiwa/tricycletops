//! Pure double-buffering queue and chunk framing logic for defmt log streaming.

pub const BUFFER_SIZE: usize = 1024;
pub const MAX_PACKET_SIZE: usize = 64;

#[derive(Debug)]
pub struct LogBuffer {
    data: [u8; BUFFER_SIZE],
    cursor: usize,
}

impl LogBuffer {
    pub const fn new() -> Self {
        Self {
            data: [0u8; BUFFER_SIZE],
            cursor: 0,
        }
    }

    pub fn remaining(&self) -> usize {
        BUFFER_SIZE - self.cursor
    }

    pub fn cursor(&self) -> usize {
        self.cursor
    }

    pub fn data(&self) -> &[u8] {
        &self.data[..self.cursor]
    }

    pub fn write(&mut self, bytes: &[u8]) -> usize {
        let n = bytes.len().min(self.remaining());
        self.data[self.cursor..self.cursor + n].copy_from_slice(&bytes[..n]);
        self.cursor += n;
        n
    }

    pub fn reset(&mut self) {
        self.cursor = 0;
    }
}

impl Default for LogBuffer {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chunk {
    pub data: [u8; MAX_PACKET_SIZE],
    pub len: usize,
    pub done: bool,
}

pub struct Controller {
    pub(crate) buffers: [LogBuffer; 2],
    pub(crate) active: usize,
    pub(crate) flush_pending: bool,
}

impl Controller {
    pub const fn new() -> Self {
        Self {
            buffers: [LogBuffer::new(), LogBuffer::new()],
            active: 0,
            flush_pending: false,
        }
    }

    pub fn write(&mut self, bytes: &[u8]) -> bool {
        let written = self.buffers[self.active].write(bytes);
        if written < bytes.len() {
            // Active buffer is full. If the alternate buffer is available, swap immediately.
            if !self.flush_pending {
                self.flush_pending = true;
                self.active ^= 1;
                let remainder = &bytes[written..];
                self.buffers[self.active].write(remainder);
                return true;
            }
            // If the alternate buffer is already pending/flushing, drop excess bytes to avoid blocking.
        }
        false
    }

    pub fn on_frame_end(&mut self) -> bool {
        if self.buffers[self.active].cursor > 0 && !self.flush_pending {
            self.flush_pending = true;
            self.active ^= 1;
            true
        } else {
            false
        }
    }

    pub fn is_flush_pending(&self) -> bool {
        self.flush_pending
    }

    pub fn get_chunk(&mut self, read_cursor: &mut usize, max_len: usize) -> Chunk {
        let max_len = max_len.min(MAX_PACKET_SIZE);
        if !self.flush_pending {
            return Chunk {
                data: [0; MAX_PACKET_SIZE],
                len: 0,
                done: true,
            };
        }

        let flush_idx = self.active ^ 1;
        let buf = &mut self.buffers[flush_idx];
        let available = buf.cursor.saturating_sub(*read_cursor);
        let len = available.min(max_len);

        let mut data = [0u8; MAX_PACKET_SIZE];
        if len > 0 {
            data[..len].copy_from_slice(&buf.data[*read_cursor..*read_cursor + len]);
            *read_cursor += len;
        }

        let done = *read_cursor >= buf.cursor;
        if done {
            buf.reset();
            *read_cursor = 0;
            if self.buffers[self.active].cursor > 0 {
                self.active ^= 1;
                self.flush_pending = true;
            } else {
                self.flush_pending = false;
            }
        }

        Chunk { data, len, done }
    }

    pub fn reset_on_disconnect(&mut self) {
        let flush_idx = self.active ^ 1;
        self.buffers[flush_idx].reset();
        self.flush_pending = false;
    }
}

impl Default for Controller {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_log_buffer_write_within_capacity() {
        let mut buf = LogBuffer::new();
        assert_eq!(buf.cursor(), 0);
        assert_eq!(buf.remaining(), BUFFER_SIZE);

        let data = [0x5au8; 100];
        let written = buf.write(&data);
        assert_eq!(written, 100);
        assert_eq!(buf.cursor(), 100);
        assert_eq!(buf.remaining(), BUFFER_SIZE - 100);
        assert_eq!(buf.data(), &data[..]);
    }

    #[test]
    fn test_log_buffer_write_overflow_clamps_and_reset() {
        let mut buf = LogBuffer::new();
        let payload1 = [0x11u8; BUFFER_SIZE - 10];
        assert_eq!(buf.write(&payload1), BUFFER_SIZE - 10);

        let payload2 = [0x22u8; 50];
        // Only 10 bytes remaining
        assert_eq!(buf.write(&payload2), 10);
        assert_eq!(buf.remaining(), 0);
        assert_eq!(buf.cursor(), BUFFER_SIZE);

        // Subsequent writes return 0
        assert_eq!(buf.write(&[0x33; 10]), 0);

        buf.reset();
        assert_eq!(buf.cursor(), 0);
        assert_eq!(buf.remaining(), BUFFER_SIZE);
        assert_eq!(buf.data().len(), 0);
    }

    #[test]
    fn test_controller_single_chunk_extraction() {
        let mut ctrl = Controller::new();
        assert!(!ctrl.is_flush_pending());

        let payload = [1, 2, 3, 4, 5, 6, 7, 8];
        ctrl.write(&payload);
        ctrl.on_frame_end();
        assert!(ctrl.is_flush_pending());

        let mut read_cursor = 0;
        let chunk = ctrl.get_chunk(&mut read_cursor, MAX_PACKET_SIZE);
        assert_eq!(chunk.len, payload.len());
        assert!(chunk.done);
        assert_eq!(&chunk.data[..chunk.len], &payload);
        assert!(!ctrl.is_flush_pending());

        // Further reads return empty done chunk
        let next_chunk = ctrl.get_chunk(&mut read_cursor, MAX_PACKET_SIZE);
        assert_eq!(next_chunk.len, 0);
        assert!(next_chunk.done);
    }

    #[test]
    fn test_controller_exact_max_packet_size_chunk() {
        let mut ctrl = Controller::new();
        let payload = [0xaau8; MAX_PACKET_SIZE];
        ctrl.write(&payload);
        ctrl.on_frame_end();
        assert!(ctrl.is_flush_pending());

        let mut read_cursor = 0;
        let chunk = ctrl.get_chunk(&mut read_cursor, MAX_PACKET_SIZE);
        assert_eq!(chunk.len, MAX_PACKET_SIZE);
        assert!(chunk.done);
        assert_eq!(&chunk.data[..chunk.len], &payload);
        assert!(!ctrl.is_flush_pending());
    }

    #[test]
    fn test_controller_multi_chunk_extraction() {
        let mut ctrl = Controller::new();
        // 150 bytes: 64 + 64 + 22 bytes
        let mut payload = [0u8; 150];
        for (i, b) in payload.iter_mut().enumerate() {
            *b = (i % 256) as u8;
        }

        ctrl.write(&payload);
        ctrl.on_frame_end();
        assert!(ctrl.is_flush_pending());

        let mut read_cursor = 0;
        let chunk1 = ctrl.get_chunk(&mut read_cursor, MAX_PACKET_SIZE);
        assert_eq!(chunk1.len, 64);
        assert!(!chunk1.done);
        assert_eq!(&chunk1.data[..64], &payload[0..64]);

        let chunk2 = ctrl.get_chunk(&mut read_cursor, MAX_PACKET_SIZE);
        assert_eq!(chunk2.len, 64);
        assert!(!chunk2.done);
        assert_eq!(&chunk2.data[..64], &payload[64..128]);

        let chunk3 = ctrl.get_chunk(&mut read_cursor, MAX_PACKET_SIZE);
        assert_eq!(chunk3.len, 22);
        assert!(chunk3.done);
        assert_eq!(&chunk3.data[..22], &payload[128..150]);

        assert!(!ctrl.is_flush_pending());
    }

    #[test]
    fn test_controller_double_buffering_swap() {
        let mut ctrl = Controller::new();

        let data1 = [0x11u8; 50];
        ctrl.write(&data1);
        ctrl.on_frame_end();
        assert!(ctrl.is_flush_pending());

        // Write data into the active alternate buffer while buffer 1 is awaiting flush
        let data2 = [0x22u8; 30];
        ctrl.write(&data2);

        // Drain buffer 1
        let mut read_cursor = 0;
        let chunk1 = ctrl.get_chunk(&mut read_cursor, MAX_PACKET_SIZE);
        assert_eq!(chunk1.len, 50);
        assert!(chunk1.done);
        assert_eq!(&chunk1.data[..50], &data1);

        // Alternate buffer automatically becomes flush pending
        assert!(ctrl.is_flush_pending());

        // Drain buffer 2
        let chunk2 = ctrl.get_chunk(&mut read_cursor, MAX_PACKET_SIZE);
        assert_eq!(chunk2.len, 30);
        assert!(chunk2.done);
        assert_eq!(&chunk2.data[..30], &data2);

        assert!(!ctrl.is_flush_pending());
    }

    #[test]
    fn test_controller_drop_on_overflow() {
        let mut ctrl = Controller::new();

        // Fill buffer 0 (1024 bytes)
        let fill_buf0 = [0xaa; BUFFER_SIZE];
        ctrl.write(&fill_buf0);

        // Writing one more byte triggers buffer swap to buffer 1 and marks flush pending
        let overflow_bytes = [0xbb; 100];
        ctrl.write(&overflow_bytes);
        assert!(ctrl.is_flush_pending());

        // Fill remainder of buffer 1
        let fill_buf1 = [0xcc; BUFFER_SIZE - 100];
        ctrl.write(&fill_buf1);

        // Both buffers are now completely full (2048 bytes buffered total).
        // Additional writes must be safely dropped without panic or blocking.
        let dropped_data = [0xff; 500];
        ctrl.write(&dropped_data);

        // Drain buffer 0: exactly 1024 bytes (16 chunks of 64 bytes)
        let mut read_cursor = 0;
        for i in 0..16 {
            let chunk = ctrl.get_chunk(&mut read_cursor, MAX_PACKET_SIZE);
            assert_eq!(chunk.len, 64);
            assert_eq!(chunk.done, i == 15);
            assert_eq!(chunk.data, [0xaa; 64]);
        }

        // Buffer 1 now automatically pending
        assert!(ctrl.is_flush_pending());

        // Drain first 100 bytes of buffer 1 (chunk of 64 bytes + chunk of 36 bytes)
        let chunk_b1 = ctrl.get_chunk(&mut read_cursor, MAX_PACKET_SIZE);
        assert_eq!(chunk_b1.len, 64);
        assert_eq!(chunk_b1.data, [0xbb; 64]);

        let chunk_b2 = ctrl.get_chunk(&mut read_cursor, 36);
        assert_eq!(chunk_b2.len, 36);
        assert_eq!(&chunk_b2.data[..36], &[0xbb; 36]);
    }

    #[test]
    fn test_controller_reset_on_disconnect() {
        let mut ctrl = Controller::new();
        ctrl.write(&[1, 2, 3, 4]);
        ctrl.on_frame_end();
        assert!(ctrl.is_flush_pending());

        ctrl.reset_on_disconnect();
        assert!(!ctrl.is_flush_pending());
    }
}
