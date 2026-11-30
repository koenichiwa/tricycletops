# usb-diagnostic-logging Specification

## Purpose
Defines the behavioral contracts for the firmware USB defmt logging transport, ensuring atomic frame integrity, non-blocking lockless queue buffering, dropped frame telemetry, and CDC-ACM USB packet streaming with Zero-Length Packet (ZLP) boundary signaling.

## Requirements

### Requirement: Atomic Frame Integrity
The logging transport SHALL commit only complete, intact encoded defmt log frames to the transmission queue and SHALL discard overflowing or incomplete frames atomically without writing partial frames to the stream.

#### Scenario: Normal frame committed intact
- **WHEN** a log message is encoded within the available queue and scratch capacity
- **THEN** the entire frame SHALL be committed atomically to the transmission stream

#### Scenario: Frame dropped on scratch buffer overflow
- **WHEN** an individual log message exceeds the maximum scratch buffer capacity
- **THEN** the frame SHALL be dropped atomically without committing any partial bytes to the queue

#### Scenario: Frame dropped on queue saturation
- **WHEN** the transmission queue lacks sufficient contiguous space for the complete encoded frame
- **THEN** the entire frame SHALL be dropped atomically without corrupting previous queued frames or leaving partial frame fragments

### Requirement: Non-blocking Lockless Buffering
The logging transport SHALL buffer log frames using a bounded, interrupt-safe SPSC BipBuffer queue, guaranteeing that logging calls never block execution contexts or delay control loop deadlines.

#### Scenario: Logging from interrupt or high-priority task context
- **WHEN** a log statement is executed from thread or interrupt context while the USB endpoint is congested or disconnected
- **THEN** the logger SHALL return immediately without blocking or spinning

### Requirement: Dropped Frame Telemetry
The logging transport SHALL maintain an atomic counter of all frames dropped due to scratch buffer overflow or transmission queue saturation.

#### Scenario: Querying dropped frame count
- **WHEN** the dropped frame count is queried via `dropped_frames()`
- **THEN** the system SHALL return the exact total count of dropped frames accumulated since system boot

### Requirement: CDC-ACM Zero-Length Packet Signaling
The USB CDC-ACM transmitter SHALL stream queued log bytes in packets up to the endpoint maximum packet size and emit a Zero-Length Packet when a chunk transmission ends on an exact maximum packet size boundary.

#### Scenario: Packet ends on exact maximum packet size boundary
- **WHEN** a log transmission chunk has a length exactly equal to the endpoint maximum packet size and the queue is drained
- **THEN** the CDC task SHALL transmit a Zero-Length Packet to trigger immediate host buffer flushing

#### Scenario: Packet ends with short packet
- **WHEN** a log transmission chunk has a length strictly less than the endpoint maximum packet size
- **THEN** the CDC task SHALL transmit the short packet without emitting an extra Zero-Length Packet
