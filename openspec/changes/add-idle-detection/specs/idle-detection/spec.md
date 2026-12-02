## ADDED Requirements

### Requirement: Idle time
The platform layer SHALL report the time since the last keyboard or pointer input on macOS, Windows and Linux (Wayland and X11), read on demand without a background timer.

#### Scenario: User is away
- **WHEN** there has been no input for 90 seconds and idle time is read
- **THEN** about 90 seconds is returned (on Wayland: zero until the threshold passed, then the time since the last input)

#### Scenario: No idle source
- **WHEN** no OS idle interface is available
- **THEN** an error naming each interface tried and why it failed is returned

### Requirement: Session events
The platform layer SHALL call back on sleep, wake, screen lock and screen unlock until the watch is dropped.

#### Scenario: Screen locks
- **WHEN** the user locks the screen
- **THEN** the callback receives `Lock`, and `Unlock` once the user unlocks

#### Scenario: Computer sleeps
- **WHEN** the computer goes to sleep and wakes again
- **THEN** the callback receives `Sleep`, then `Wake`

#### Scenario: Another user's session on Linux
- **WHEN** logind reports a lock for a session other than the app's own
- **THEN** no event is delivered
