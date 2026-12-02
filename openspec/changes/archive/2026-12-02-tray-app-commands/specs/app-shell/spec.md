## ADDED Requirements

### Requirement: About and Quit placement
About and Quit SHALL be offered in the tray menu. The main window SHALL show About and Quit buttons only when there is no tray icon.

#### Scenario: Tray icon present
- **WHEN** the tray icon is shown and the main window is open
- **THEN** the window shows no About or Quit button, and the tray menu offers "About Lurky…" and "Quit"

#### Scenario: No tray icon
- **WHEN** no tray icon could be created and the main window is open
- **THEN** the window shows About and Quit buttons
