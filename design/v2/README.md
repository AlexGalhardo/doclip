# UI v2 (approved on 2026-12-26, synced with the app on 2026-12-27)

Proposal of 2026-12-26 for every screen of DoClip, made with the FigCraft MCP (0.21.0) and refreshed on **2026-12-27** (plan 035) to match the current desktop, web, and Android interface decisions for v0.17.0:

- **Sign in, create account, recovery, and backup codes (desktop, web, Android):** centred form alone on the background (no film stills, no card), centred logo and title, no subtitle in Sign in or Create account, first run as "Create your account" without sign-in or recovery links, and footer with theme toggle and version.
- **Sidebar (desktop, web):** theme toggle on its own line (sun or moon on the left), followed by the user with the version below the name (`v0.16.0`) and the sign-out icon on the right (no `...` menu).
- **Full-height panels and floating video (desktop, web):** panels reach the bottom of the window on every screen, including when the floating video covers only the bottom end of the right-hand panel (`02-baixar-vazio`).
- **Download (desktop, web):** empty state panel (`02-baixar-vazio`) with download icon and message before pasting a link, plus full-height form panel when a link is pasted (`02-baixar`).
- **Dialogs (desktop, web):** centred and sized to their content (`09-editar-playlist`).
- **Settings:** "Language" without "(i18n)", language names without "(Default)", theme hint pointing to the foot of the sidebar, and change password + backup codes rows.
- **Assistants (desktop):** includes the plan 031 channel playlist request ("Download every playlist of this channel as MP3") and full-height columns with the collapsed tools reference.
- **Library rail & Artist/Playlist organization (`01-biblioteca`, `09b-nova-playlist`, updated for v0.18.1):** **Categories** now sit at the top of the Library left rail above **Playlists** for immediate filtering without scrolling; nested playlists render inside collapsible **Artist / parent folder** accordions with aggregated counts; and the **New playlist** dialog (`09b-nova-playlist`) offers a two-mode switch (**Artist / folder** vs. **Playlist inside artist**) plus quick creation inside an artist from its `...` menu.
- **v0.19.0 sync (`01-biblioteca`, `02-baixar-vazio`, `02-baixar`, `05-historico`, `09-editar-playlist`, Android `05-baixar` & `09-historico`):** Download copy reflects **31+ sites and any public video webpage**, History includes the **Export** action (desktop/web dropdown and Android `.TXT` / `.CSV` / `.JSON` / `.XLSX` / `.PDF` chips), and playlist management includes **`.zip` / `.rar`** collection archive export.
- **v0.20.0 sync (`04b-converter`, `04c-transcrever`, `07b-licencas`, `07c-reportar-bug`, `07-configuracoes`, Android `08b-converter`, `08c-transcrever`, `11-licencas`, `12-reportar-bug`):** Unified design system & sidebar parity with Toolsusy — **Convert** (Video/Audio/GIF/Compress with EBU R128 `-16 LUFS` normalization) and **Transcribe** (local `whisper.cpp` models + TXT/SRT/VTT export + attach subtitles) added to primary nav; **Ecosystem section** separated by `<hr/>` linking **Toolsusy** (`https://alexgalhardo.github.io/toolsusy/`) and **Stuarty** (`https://stuarty.com/`); **History** moved to sidebar footer alongside **Licenses** and dedicated **Report Bug** (removed from Settings); **Go Back** button placed to the left of page titles across all screens.
- **Android:** single Download tab, Edit without framing buttons, vertical 60-second parts list, History 5-format export chip bar, Settings behind the gear, floating video window on Library, and the native full-screen player (`PlayerDialog`) as built.

| Path | Content |
| :--- | :--- |
| `00-design-system.png` | Colours, text, components, states, icons, words and measures |
| `desktop-2560x1080/` | The 15 desktop and web screens, contact sheet, and the editable `.figcraft` with every frame, Android included |
| `android-412x915/` | The 11 Android screens and contact sheet |
| `tema-claro/` | Light theme samples (desktop and Android, including sign-in) |
| `monitors/` | The desktop/web screens in JPG, contact sheets, and an editable `.figcraft` for each size, on the ten most used desktop sizes (StatCounter, November 2026), plus 3440x1440 and 3840x2160 |
| `antes-e-depois/` | v0.16.0 and the proposal side by side, both at 1440x900 |
| `learn/` | **Proposal for v0.17.2, waiting for approval:** the Learn screen about video and audio formats (4 desktop and web tabs, 5 Android frames and the `.figcraft`), built by `python learn.py`. File sizes shown are estimates, not yet measured |

## Rebuild

```bash
python build_screens.py check         # looks for text outside the window or over other text, in every size and theme
python build_screens.py main          # design system, 2560x1080, Android and light theme
python build_screens.py monitors [n]  # all the monitor sizes, or one
python overview.py                    # contact sheets
```

Needs Pillow, the Segoe UI font (only to estimate widths) and `web/node_modules` (Lucide icons).

The frames are from the open movies of the Blender Foundation (CC BY), the same ones used by the site. They replace the
gradient thumbnails of earlier rounds, and no personal video appears.
