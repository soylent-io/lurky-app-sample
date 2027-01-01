# Spec Delta

## MODIFIED Requirements

### Requirement: About and Quit placement
About and Quit SHALL be offered in the tray menu, after its first section, which holds "Open Lurky" and the status line; the update item SHALL be between them and read "Update to <version>…" while an update is known and not skipped, and "Check for Updates…" otherwise (see `auto-update`). The main window SHALL show About and Quit buttons only when there is no tray icon. About SHALL open the About window.

#### Scenario: Tray icon present
- **WHEN** the tray icon is shown and the main window is open
- **THEN** the window shows no About or Quit button, and the tray menu offers "Open Lurky" first, the status line right under it, and "About Lurky", "Check for Updates…" and "Quit" last

#### Scenario: No tray icon
- **WHEN** no tray icon could be created and the main window is open
- **THEN** the window shows About and Quit buttons

#### Scenario: Known update
- **WHEN** an automatic check found version 0.2.1
- **THEN** the item after "About Lurky" reads "Update to 0.2.1…" and opens the update window

## ADDED Requirements

### Requirement: Updates in the macOS app menu
On macOS the app menu SHALL offer "Check for Updates…" after About.

#### Scenario: Updates from the app menu
- **WHEN** the user chooses "Check for Updates…" in the app menu
- **THEN** the update window opens and shows the result of the check (see `auto-update`)
