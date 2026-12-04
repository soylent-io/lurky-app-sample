## MODIFIED Requirements

### Requirement: About and Quit placement
About and Quit SHALL be offered in the tray menu, after "Open Lurky" and the status line. The main window SHALL show About and Quit buttons only when there is no tray icon. About SHALL open the About window.

#### Scenario: Tray icon present
- **WHEN** the tray icon is shown and the main window is open
- **THEN** the window shows no About or Quit button, and the tray menu offers "Open Lurky" first and "About Lurky" and "Quit" last

#### Scenario: No tray icon
- **WHEN** no tray icon could be created and the main window is open
- **THEN** the window shows About and Quit buttons

## ADDED Requirements

### Requirement: About window
About SHALL open a small window titled "About Lurky" with the app name, version, license, third-party licenses and a Close button. Opening it SHALL NOT open or focus the main window.

#### Scenario: About without the main window
- **WHEN** the main window is closed and the user chooses "About Lurky" in the tray menu
- **THEN** only the About window opens

#### Scenario: Close About
- **WHEN** the user presses Close in the About window
- **THEN** the About window closes and the app keeps running
