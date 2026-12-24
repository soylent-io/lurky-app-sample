# app-shell Specification

## Purpose

Defines the desktop application's lifecycle on macOS, Windows and Linux: launching, showing and closing the main window, quitting, single-instance behavior, logging, theme and footprint targets.

## Requirements

### Requirement: Launch shows the main window
The application SHALL open its main window when launched by the user, on macOS, Windows and Linux.

#### Scenario: First launch
- **WHEN** the user launches the application and no instance is running
- **THEN** the main window is shown and focused within 2 seconds on reference hardware

### Requirement: Closing the window keeps the app running
Closing the main window SHALL destroy the window and release its rendering resources while the process keeps running. Only an explicit quit action SHALL end the process.

#### Scenario: Close window
- **WHEN** the user closes the main window
- **THEN** the window disappears and the process keeps running

#### Scenario: Reopen after close
- **WHEN** the window was closed and the user launches the application again
- **THEN** the running instance creates and shows a new main window

### Requirement: Explicit quit
The application SHALL provide a Quit action (application menu on macOS, window menu or shortcut on Windows and Linux) that ends the process.

#### Scenario: Quit
- **WHEN** the user chooses Quit
- **THEN** pending settings writes complete and the process exits with code 0

### Requirement: Single instance
Only one instance SHALL run per user session. A second launch SHALL activate the running instance and exit.

#### Scenario: Second launch
- **WHEN** an instance is running and the user launches the application again
- **THEN** the running instance shows and focuses its main window and the second process exits with code 0

#### Scenario: Stale instance marker
- **WHEN** a previous instance crashed and left its instance marker behind
- **THEN** a new launch starts normally as the first instance

### Requirement: Log files
The application SHALL write logs to a `logs` directory inside the platform data directory, rotate them daily and keep at most 7 files. Logs MUST NOT contain secrets.

#### Scenario: Log location
- **WHEN** the application runs
- **THEN** a log file exists in `<platform data dir>/logs/`

#### Scenario: Rotation
- **WHEN** more than 7 daily log files would exist
- **THEN** the oldest files are deleted so at most 7 remain

### Requirement: Window theme
Windows SHALL use the theme chosen in the theme setting. Changing the setting SHALL apply immediately to open windows. With `system`, the application SHALL pick up an OS light/dark switch at the latest when a window opens or gains focus, without a polling timer while no window is open.

#### Scenario: Explicit theme
- **WHEN** the user picks `dark` in the theme picker
- **THEN** the open main window switches to the dark theme immediately, whatever the OS mode

#### Scenario: Follow the OS
- **WHEN** the theme setting is `system` and the user switches the OS to dark mode, then focuses or opens the main window
- **THEN** the window uses the dark theme

### Requirement: Footprint targets
The release build's footprint (binary size, resident memory, idle CPU) SHALL be measurable on demand with `cargo xtask footprint` against the targets in `footprint-targets.md` on every supported platform. The targets are desired values, not hard limits: a miss is a warning, recorded in `docs/footprint.md`, and never fails a test or build. CI and release builds SHALL NOT measure the footprint.

#### Scenario: Binary size
- **WHEN** the footprint tool runs against a release binary
- **THEN** it reports the binary size against the ~20 MB target

#### Scenario: Memory with window open
- **WHEN** the main window has been open and untouched for 10 seconds
- **THEN** the footprint tool reports resident memory against the ~100 MB target

#### Scenario: Memory with no window
- **WHEN** the main window has been closed for 10 seconds
- **THEN** the footprint tool reports resident memory against the ~50 MB target

#### Scenario: Idle CPU
- **WHEN** the application runs for 60 seconds with no user input and no changing content on screen
- **THEN** the footprint tool reports average CPU usage against the ~0% target (warning at 0.5% of one core or more)

#### Scenario: Target missed
- **WHEN** a measurement misses its target
- **THEN** the footprint tool prints a warning and still exits with code 0

#### Scenario: CI build
- **WHEN** CI or the release workflow builds the app or its installers
- **THEN** no size or footprint is measured or reported

### Requirement: Rendering fallback
The application SHALL fall back to software rendering when hardware-accelerated rendering cannot be initialized.

#### Scenario: No GPU context
- **WHEN** the accelerated renderer fails to initialize
- **THEN** the main window is shown using software rendering and a warning is logged

### Requirement: About and Quit placement
About and Quit SHALL be offered in the tray menu, after its first section, which holds "Open Lurky" and the status line. The main window SHALL show About and Quit buttons only when there is no tray icon. About SHALL open the About window.

#### Scenario: Tray icon present
- **WHEN** the tray icon is shown and the main window is open
- **THEN** the window shows no About or Quit button, and the tray menu offers "Open Lurky" first, the status line right under it, and "About Lurky" and "Quit" last

#### Scenario: No tray icon
- **WHEN** no tray icon could be created and the main window is open
- **THEN** the window shows About and Quit buttons

### Requirement: About window
About SHALL open a small window titled "About Lurky" with the app name, version, license, third-party licenses and a Close button. Opening it SHALL NOT open or focus the main window.

#### Scenario: About without the main window
- **WHEN** the main window is closed and the user chooses "About Lurky" in the tray menu
- **THEN** only the About window opens

#### Scenario: Close About
- **WHEN** the user presses Close in the About window
- **THEN** the About window closes and the app keeps running

### Requirement: Windows app icon
On Windows, `lurky.exe` SHALL embed the app icon in every packaged size and version info naming the app "Lurky - Sample App". Every app window SHALL show the app icon in its title bar and taskbar button, at the sizes for the window's display scale.

#### Scenario: Shortcut to the exe
- **WHEN** a shortcut points at `lurky.exe` (a pinned taskbar item, Explorer)
- **THEN** it shows the app icon, and the file's properties name "Lurky - Sample App"

#### Scenario: Window icons
- **WHEN** an app window opens, or moves to a display with another scale
- **THEN** its title bar and taskbar button show the app icon at that display's icon sizes
