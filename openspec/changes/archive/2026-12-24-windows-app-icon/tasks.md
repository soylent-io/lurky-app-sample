## 1. Windows icon

- [x] 1.1 `build.rs` embeds the icon and version info when the target is Windows
- [x] 1.2 `lurky_platform::windows::set_window_icon`: big and small icons at the window's DPI, set after opening and on a DPI change; 32 px icon at creation
- [x] 1.3 Tests: version-info names equal `APP_NAME`; every `.ico` image is in `lurky.exe`; each icon kind gets its own size; a rescaled window gets its icon again

## 2. Tray menu

- [x] 2.1 Status line in the first section, with a test
