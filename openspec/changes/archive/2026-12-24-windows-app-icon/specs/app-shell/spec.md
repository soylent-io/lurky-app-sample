## MODIFIED Requirements

### Requirement: About and Quit placement
About and Quit SHALL be offered in the tray menu, after its first section, which holds "Open Lurky" and the status line. The main window SHALL show About and Quit buttons only when there is no tray icon. About SHALL open the About window.

#### Scenario: Tray icon present
- **WHEN** the tray icon is shown and the main window is open
- **THEN** the window shows no About or Quit button, and the tray menu offers "Open Lurky" first, the status line right under it, and "About Lurky" and "Quit" last

#### Scenario: No tray icon
- **WHEN** no tray icon could be created and the main window is open
- **THEN** the window shows About and Quit buttons

## ADDED Requirements

### Requirement: Windows app icon
On Windows, `lurky.exe` SHALL embed the app icon in every packaged size and version info naming the app "Lurky - Sample App". Every app window SHALL show the app icon in its title bar and taskbar button, at the sizes for the window's display scale.

#### Scenario: Shortcut to the exe
- **WHEN** a shortcut points at `lurky.exe` (a pinned taskbar item, Explorer)
- **THEN** it shows the app icon, and the file's properties name "Lurky - Sample App"

#### Scenario: Window icons
- **WHEN** an app window opens, or moves to a display with another scale
- **THEN** its title bar and taskbar button show the app icon at that display's icon sizes
