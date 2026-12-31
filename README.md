# Ryuken

Living wallpapers and desktop widgets for Windows, in one small `.exe`. The wallpaper runs behind your icons, the widgets sit on top of it, and every colour in the app comes from the scene you pick.

![The Ryū scene running behind a desktop with widgets](docs/desktop.jpg)

![Picking a scene on the folding screen](docs/hub.jpg)

## What it does

- **Nine animated scenes**, drawn in code, each in three colourways with its own sliders. The dragon in Ryū follows your pointer, the Koi pond ripples when you click the desktop, and Mercury reaches for the cursor.
- **Your own files**: any picture, or a looping video.
- **Ten widgets**: clock (four faces), calendar, weather, system, now playing, sound, note, tasks, focus timer, photo.
- **Desktop cleanup**: hide the icons, tuck the taskbar away, switch dark mode.

`Ctrl+Alt+R` opens Ryuken. `Ctrl+Alt+N` goes to the next scene. Quitting from the tray brings your old wallpaper back.

## On an older PC

Ryuken is written in Rust and draws with the Direct3D and Direct2D already in Windows. There is no browser inside and nothing to install. On the build machines, which have four processor cores and no graphics card, it uses about 14 MB of its own memory with the wallpaper moving.

- It times its own drawing. If the graphics chip struggles, the wallpaper drops to fewer pixels and then fewer frames, and climbs back when there is room.
- Widgets are redrawn only when what they show changes.
- Motion stops behind full windows and games, on battery, and while the screen is off.
- Settings, Motion has a **Light** step at 15 frames a second and a **Still** one that draws a single picture.

It needs Windows 10 or 11, 64-bit, and a graphics chip with DirectX 10. Without one it still runs, drawing on the processor.

## Get it

Every push builds it: open the latest run under Actions and download `Ryuken-windows`. The file is not code-signed, so Windows SmartScreen warns the first time.

## Work on it

```bash
cargo run                              # on Windows
cargo test                             # anywhere
cargo run -- --render pictures         # every scene, widget and page as PNG
```

| Where | What is in it |
| --- | --- |
| `shaders/` | The shader scenes |
| `src/scenes/` | The scene list, the dragon and the koi |
| `src/gfx.rs` | Drawing |
| `src/hub.rs`, `src/widgets.rs` | The control window and the widgets |
| `src/wall.rs`, `src/governor.rs` | The wallpaper and its speed control |
| `src/system.rs`, `src/feeds.rs` | Windows itself: desktop, taskbar, music, sound, weather |

To add a shader scene, write a file in `shaders/` and give it an entry in `src/scenes/defs.rs`.

`scripts/smoke.ps1` uses the app on a real desktop with a mouse and keyboard. It runs on every push.

## Privacy

Nothing leaves the computer except the weather lookup: your chosen city goes to [Open-Meteo](https://open-meteo.com). Sound levels are read live for the Sound widget and never stored.
