# The LosOS app's icons

Every file here except this README, `make.py` and `draw.py` is made by
`make.py` from the salmon cut-out in losos-project/common (the command is at
the top of `make.py`). Change the drawing there, run it, and commit what it
writes. Each platform gets the shape its own guidelines ask for.

| Platform | Files | Shape |
|---|---|---|
| macOS | `icon.icns` (16 to 1024 px) | Apple's macOS grid: a continuous-corner square of 824 px on a 1024 px canvas, the water inside it, the fish on the water, and the system's soft drop shadow under the square. |
| iOS and iPadOS | `ios/` (1024 px, `Contents.json`) | One opaque square per appearance with no rounded corners, since iOS masks the corners itself and Xcode makes the smaller sizes. A dark version on deep water and a tinted (greyscale) version for iOS 18's home screen looks. |
| Android | `android/` (`mipmap-*`, `mipmap-anydpi-v26`) | An adaptive icon: a 108 dp water layer and a 108 dp fish layer with the whole fish inside the 66 dp safe circle, so any launcher mask keeps it; a monochrome layer for Android 13's themed icons; a rounded square and a round 48 dp icon for Android 7. |
| Windows | `icon.ico` (16, 20, 24, 32, 40, 48, 64, 96, 256 px) | Fluent's free-standing style: the fish on its own with a soft shadow and no tile, turned to lie along the diagonal so it fills the square. |
| Linux | `icon.png` (512 px) and `16x16.png` to `256x256.png` | The same free-standing fish at freedesktop's hicolor sizes. Tauri files each one under `usr/share/icons/hicolor/<size>/apps/` in the AppImage, and `icon.png` is also the window icon. |
| Tray and menu bar | `tray/` (24, 48 px and `-mac`) | The fish alone while nothing is synced, and with a badge for up to date, syncing, paused or failed (`badge.py`). macOS takes the black `-mac` ones as a template and colours them for its menu bar. |

`tauri.conf.json` lists the desktop files. The phone projects are generated
at build time, so `scripts/tauri-mobile.sh` copies `android/` and `ios/` into
them after `tauri android init` or `tauri ios init`. The AltStore source
(`handbook/scripts/altstore-source.ts`) shows `ios/AppIcon-1024.png`.

The water is the admin pages' accent colour, `#0e6e7d`, as a gradient.
