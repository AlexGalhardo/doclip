# 035 — The design files match the app again

- Priority: P2 (rule of the owner, 2026-12-27: every UI change has its change in `design/`, made with FigCraft). Effort: M. Risk: LOW.
- Surfaces: `design/v2/` only. Read `.agents/rules/figcraft-design.md` and `.agents/skills/figcraft-mcp/SKILL.md` first. Edit the scripts
  (`desktop.py`, `mobile.py`, `ds.py`, `build_screens.py`) and render again; never the outputs by hand.

The app moved ahead of the approved pictures on 26 and 27/12, by decision of the owner. To bring into the design, in every size and theme that shows them:

| Screen | Now in the app |
| :--- | :--- |
| Sign in, create account, recovery, codes (desktop, web, Android) | The form alone, centred, on the background: no film stills, no card. Logo and title centred. No subtitle in Sign in and Create account. First run: "Create your account", without links to sign in or recover |
| Sidebar (desktop, web) | Theme on a line of its own (sun or moon on the left); then the user with the version below the name (`v0.16.0`) and the sign-out icon on the right. No "..." menu |
| Every screen (desktop, web) | Panels reach the bottom of the window, also with the floating video, which covers only the end of the panel on the right |
| Download (desktop, web) | Without a link: a panel with an icon and "The video and its form show up here when you paste a link" |
| Dialogs (desktop, web) | Centred, as tall as their content |
| Settings | "Language" without "(i18n)"; "English" without "(Default)"; the theme hint points to the foot of the sidebar; change password and backup codes |
| Assistants (desktop) | The request of plan 031, "Download every playlist of this channel as MP3" |
| Android | One Download tab; Edit without the framing buttons; Settings behind the gear; the player as built (compare with the app, not with the old picture) |

Compare each new picture with the app open at the same size, not with this table alone. Where they differ by a mistake of the app, report it instead of drawing it.

Done when `python build_screens.py check` finds nothing, `main`, `monitors` and `overview.py` ran, and `design/v2/README.md` says the date of the change.
From then on a change of the interface brings its change in `design/v2/` in the same delivery: add this sentence to `.agents/rules/figcraft-design.md` and to `.agents/workflows/orchestrated-session.md`.
