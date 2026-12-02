# Spec Delta

## Purpose

Defines the tray (menu bar) icon that gives the always-running application a visible presence and a way to open the main window or quit while no window is open.

## ADDED Requirements

### Requirement: Tray icon
While the application runs, it SHALL show an icon in the macOS menu bar, the Windows notification area, or the Linux status area (StatusNotifierItem host). The icon's tooltip SHALL name the application. On macOS the icon SHALL follow the menu bar's light/dark appearance.

#### Scenario: Icon shown
- **WHEN** the application starts
- **THEN** its icon appears in the menu bar / notification area / status area

#### Scenario: No status area on Linux
- **WHEN** the Linux session has no StatusNotifierItem host
- **THEN** the application runs without an icon, logs a warning if the icon cannot be created, and a relaunch still opens the main window

#### Scenario: Icon removed on quit
- **WHEN** the application quits
- **THEN** the icon is removed and no stale icon remains in the notification area

### Requirement: Tray menu
The icon SHALL offer a menu with "Open" and "Quit" items naming the application. Open SHALL show and focus the main window, creating it if it is closed. Quit SHALL behave like the Quit action.

#### Scenario: Open from the menu
- **WHEN** the main window is closed and the user chooses Open in the tray menu
- **THEN** a new main window is shown and focused, in front of other applications

#### Scenario: Open while the window is open
- **WHEN** the main window is open behind other windows and the user chooses Open
- **THEN** the main window is brought to the front and focused

#### Scenario: Quit from the menu
- **WHEN** the user chooses Quit in the tray menu
- **THEN** pending settings writes complete and the process exits with code 0

### Requirement: Tray click
On Windows and Linux a left click on the icon SHALL open the main window as Open does, and the menu SHALL open on right click. On macOS a click SHALL open the menu.

#### Scenario: Left click on Windows or Linux
- **WHEN** the user left-clicks the tray icon on Windows or Linux
- **THEN** the main window is shown and focused

#### Scenario: Click on macOS
- **WHEN** the user clicks the menu bar icon on macOS
- **THEN** the tray menu opens
