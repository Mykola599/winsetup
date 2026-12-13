# WinSetup

Fast post-install setup for Windows 11. One exe, Rust + egui. English / Русский (Settings).

- **Programs**: 170+ apps with icons, categories, search. Not in the list? Search the whole winget catalog and add the result.
- **Presets**: one-click bundles (Programmer, Gaming PC, Everyday, Privacy, PC health check, Creator, Office, Clean Windows).
- **My PC**: system info, quick Windows tools, repair actions (SFC, DISM, DNS, network reset...).
- **Office**: install Microsoft Office with the official Office Deployment Tool: edition, apps, languages, architecture, offline files, repair/update, license status, your own product key (no activation workarounds).
- **Tweaks**: 50+ registry / PowerShell tweaks, each with undo, restore point first.
- **Debloat**: remove / restore preinstalled Microsoft apps.
- **Disks**: visual disk map; shrink, extend, create, delete volumes, change letters.
- **Settings**: language, dark/light, interface size (buttons), download connections, safety options.

## Build
    cargo build --release
Always run the release exe (`target\release\winsetup.exe`). A plain `cargo run` builds a debug version, which is much slower.
Result: `target\release\winsetup.exe` (asks for administrator rights).

## Where programs come from
1. `apps\` folder next to the exe (flash drive, offline).
2. Official publisher link from `data/apps.json`. A downloaded installer is run only if it has a valid digital signature (Settings).
3. winget (Microsoft's package manager, verifies hashes). Installers run at below-normal priority so the PC stays responsive.

## Flash drive layout
    winsetup.exe
    apps\    offline installers (file names = "local" in data\apps.json)
    icons\   <app id>.png, overrides downloaded icons
    data\    optional apps.json / tweaks.json / appx.json overriding built-in lists

Icons are downloaded once into %APPDATA%\WinSetup\icons (can be switched off in Settings).

## Add things (no recompiling when using data\)
Edit the JSON. A tweak action is `reg` (hive, path, name, kind dword/string, value, undo; undo null = delete value) or `cmd` (PowerShell run / undo). Fields `name_ru`, `desc_ru` hold the Russian text.

## Code map
    src/main.rs      start
    src/app.rs       state, background jobs
    src/i18n.rs      languages
    src/theme.rs     colors and style
    src/data.rs      JSON models
    src/download.rs  parallel downloader
    src/install.rs   install flow, Appx
    src/search.rs    winget search
    src/icons.rs     icon cache
    src/tweaks.rs    tweaks + restore point
    src/disks.rs     disk operations
    src/settings.rs  saved settings
    src/ui/*         one file per tab + widgets

## Releases (GitHub)
Push the project to GitHub. Every push builds `WinSetup.exe` in GitHub Actions (Actions -> latest run -> Artifacts).
To publish a download for everyone, create a tag:

    git tag v0.1.0
    git push origin v0.1.0

The release page then gets `WinSetup.exe` and its `.sha256` checksum automatically.

The exe is one file: the C runtime is linked statically and all data is embedded, so nothing has to be installed.
It is not code-signed, so Windows SmartScreen may show "unknown publisher" (More info -> Run anyway). It asks for administrator rights on start, that is expected.
Commit `Cargo.lock` to the repository.

## Linux
Not supported: the program edits the Windows registry, Appx packages and uses winget. A separate Linux edition would need its own backends.
