# Ryuken

Living wallpapers and desktop widgets for Windows. The wallpaper runs behind your icons, the widgets sit on top of it, and every colour in the app comes from the scene you pick.

![The Ryū scene running behind a desktop with widgets](docs/desktop.jpg)

![Picking a scene on the folding screen](docs/hub.jpg)

## What it does

- **Nine animated scenes**, drawn in code, each in three colourways with its own sliders. The dragon in Ryū follows your pointer, the Koi pond ripples when you click the desktop, and Mercury reaches for the cursor.
- **Your own files**: any picture, or a looping MP4 or WebM.
- **Ten widgets**: clock (four faces), calendar, weather, system, now playing, sound, note, tasks, focus timer, photo.
- **Desktop cleanup**: hide the icons, tuck the taskbar away, switch dark mode.
- **Stays out of the way**: motion stops behind full windows and games, and on battery.

`Ctrl+Alt+R` opens Ryuken. `Ctrl+Alt+N` goes to the next scene. Quitting from the tray brings your old wallpaper back.

## Get it

Every push builds an installer and a portable `.exe`: open the latest run under Actions and download `Ryuken-windows`. They are not code-signed, so Windows SmartScreen warns the first time.

## Work on it

```bash
npm install
npm run dev        # the app; the wallpaper and widgets need Windows
npm run demo       # the same interface on a pretend desktop, in any browser
npm test
npm run dist       # installer and portable build, on Windows
```

| Folder | What is in it |
| --- | --- |
| `src/scenes` | The wallpapers. Shaders in `shaders.ts`, creatures in `ryu.ts` and `koi.ts` |
| `src/shared` | State, colourways, widget list |
| `src/ui` | Hub, widgets, styles |
| `src/main` | Windows integration, tray, files |
| `src/demo` | The browser demo |

To add a shader scene, write a fragment in `shaders.ts` and give it an entry in `shared/scenes.ts`; the hub, tray and tests pick it up.

## Privacy

Nothing leaves the computer except the weather lookup: your chosen city goes to [Open-Meteo](https://open-meteo.com). Sound levels are read live for the Sound widget and never stored.
