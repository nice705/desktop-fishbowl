# Phase 1 manual test (Windows 10 and 11)

CI compiles the app and runs the domain tests. It does not open a desktop session, so these checks are still by hand. Do not treat a green CI run as proof that the overlay looks right.

## Setup

A Windows PC without Rust or Visual Studio can use the pull request's **windows installer** job. Download the `desktop-fishbowl-windows` artifact and run the `desktop-fishbowl_*_x64-setup.exe` file inside it. That installs the app. The same artifact also contains `desktop-fishbowl.exe`, which runs without the installer. The package does not include the WebView2 runtime. Windows 11 already has it. Windows 10 needs the system Evergreen runtime installed separately if it is missing.

To build locally instead:

1. Install Rust stable, the Visual Studio C++ build tools, and the WebView2 runtime.
2. From the repo root, install a Tauri 2 CLI and build:

   ```
   cargo install tauri-cli --version 2 --locked
   cargo tauri build --manifest-path src-tauri/Cargo.toml
   ```

   `cargo tauri dev` also works if something is serving `ui/` at `http://127.0.0.1:1420` (for example `python -m http.server 1420` from `ui/`).

Either way, use a PNG you already cut out, with a transparent background and the fish facing right (head on the right). Do not commit that file.

## Checks

- One process. The window is borderless, not in the taskbar, and typing in the app that was focused before launch still goes to that app.
- The tray menu is 添加鱼, 暂停, 退出. After pause, the middle item reads 继续.
- A non-PNG, an opaque PNG, and a fully empty transparent PNG are rejected. The previous fish, if any, stays.
- A valid cutout shows exactly one fish over the primary monitor work area. The taskbar is not covered. Clicks land on the window underneath, including on the fish itself.
- The fish wanders, turns in a curve, flips horizontally when it changes direction, and does not leave the overlay. The tail and body have a slight wave. A right-facing source keeps the wave on the tail.
- Pause freezes the fish in place, including the wave. Resume continues from that spot. The tray still works while the overlay ignores the mouse. Quit removes the window and the tray icon.
- Adding another PNG replaces the fish. `%APPDATA%\desktop-fishbowl\sprites\` contains only `fish.png`.
- Starting the app again does not create a second overlay.
- On a scaled display (for example 150%), the fish stays inside the work area and is not a blur of the whole window.
- While a fish is added and while it swims, the process has no remote connection that carries the photo. The picture stays in that app-data folder.
