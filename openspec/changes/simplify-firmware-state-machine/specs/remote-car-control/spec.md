# Spec Delta

## MODIFIED Requirements

### Requirement: Autonomous Peripheral Command Watchdog
The firmware SHALL enforce an autonomous 500ms watchdog timeout while connected and actively moving. If no valid drive command is received on characteristic `fff1` within 500ms while moving, the peripheral SHALL immediately halt both wheel motors and enter a stationary stopped state.

#### Scenario: Normal command stream keeps motors active
- **GIVEN** an active BLE connection with motors running
- **WHEN** drive commands arrive at a rate faster than 500ms
- **THEN** wheel motor actuation SHALL continue uninterrupted

#### Scenario: Command stream interruption triggers safety halt
- **GIVEN** an active BLE connection with motors running
- **WHEN** 500ms elapses without receiving a new drive command
- **THEN** the firmware SHALL stop both wheel motors and transition to the stationary stopped state

#### Scenario: Recovery upon receiving valid command
- **GIVEN** the peripheral is stationary and stopped while connected
- **WHEN** a valid non-zero drive command is received on characteristic `fff1`
- **THEN** the firmware SHALL actuate the motors according to the new command and arm the 500ms watchdog

#### Scenario: Disconnection halts motors and disarms watchdog
- **GIVEN** an active BLE connection with motors running or stationary
- **WHEN** the central disconnects or the link is terminated
- **THEN** the firmware SHALL immediately halt both wheel motors, disarm the 500ms command watchdog, and remain stopped while disconnected

### Requirement: Peripheral Operational State Indication
The peripheral SHALL drive the status indicator LED to reflect its current connection state: 1Hz blinking (500ms ON / 500ms OFF) when advertising/disconnected, and solid ON when connected to a central.

#### Scenario: Advertising state indication
- **GIVEN** the peripheral is not connected to a central
- **WHEN** BLE advertising is active
- **THEN** the status LED SHALL blink at 1Hz (500ms ON / 500ms OFF)

#### Scenario: Connected state indication
- **GIVEN** a central establishes a BLE connection
- **WHEN** the connection is active, whether moving or stationary
- **THEN** the status LED SHALL remain solid ON

#### Scenario: Failsafe state indication
- **GIVEN** an active BLE connection
- **WHEN** the command watchdog times out or a motor actuator error occurs while connected
- **THEN** the status LED SHALL remain solid ON while connection is maintained and SHALL NOT strobe at 5Hz

#### Scenario: Disconnection transitions back to advertising
- **GIVEN** the peripheral is connected to a central
- **WHEN** the central disconnects or the link is terminated
- **THEN** the status LED SHALL immediately return to the 1Hz advertising blink pattern
