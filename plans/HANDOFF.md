# Handoff of 2026-12-26, 20:15 BRT

Three agents were stopped in the middle of their tasks because the usage quota was ending. Everything is in local commits.
The last commit of each lane, "chore: save unfinished work, not compiled or reviewed", may not compile.

To continue a lane: open the agent inside its folder, read `git show HEAD`, then `git reset --soft HEAD~1` to get the
unfinished files back as changes, compile, and go on with the plan. Rules for every lane: `plans/handoff/EXECUTOR.md`
(`C:/doclip-scratch` there is an example: use any folder outside the repository, the same for all lanes).

## `C:/dev/doclip-wt/core`, branch `advisor/core`: desktop, plan 028

Reviewed up to `a8d21c3` (theme, components, sizes, menu, Library; opened in the app at three sizes, both themes).
`9d64ef5` has the corrections asked in the review and is not reviewed. The unfinished commit is Edit video (`edit_video.rs`,
`studio.rs`, `preview.rs`, `common.rs`) and its texts in `shared/i18n.rs`.

Left: steps 6 and 7 of the plan. Also:
- in Edit and 60 seconds the video fills the height between the header and the timeline;
- Assistants without technical words, following `design/v2/desktop-2560x1080/06-assistentes.png`, with every setup option kept;
- no English left in dialogs and messages in pt and es;
- `cfg.auto_logout_desc` does not exist in `shared/i18n.rs`: add it in the three languages, with a test that finds missing keys;
- the web app is the second reference for layout and texts (`web/resources/js/i18n.ts`).

Join into about 5 commits: `ee9232d`; `6ca9228`; `0c61070 63e8d4c b83796c`; `2eb6300 871a60f b30c073 a8d21c3 9d64ef5`; `845560f
09ae420`; then the new screens.

## `C:/dev/doclip-wt/mobile`, branch `advisor/mobile`: Android, plan 029

Reviewed up to `e5e9af3` (tokens, components, five tabs, Library; tested on the emulator over an older version, data kept,
a cut has sound from its start). The unfinished commit is the start of step 5: texts and formats.

Left: steps 5 to 7 of the plan. Also:
- the floating mini video covers the export button of Edit;
- Edit without the framing chips and the green frame over the video;
- messages follow the language of the app and speak of the library, not of the Vault;
- Enter signs in; Watch uses drawn icons and one speed button; status and navigation bars follow the theme;
- categories shown as "Sci fi" (rule of `category_title` in the desktop), sizes with one decimal and a comma in pt and es;
- "Todas Categorias" becomes "Todas as categorias".

## `C:/dev/doclip-wt/web`, branch `advisor/web`: password and backup codes, plan 018

Starts at the release branch, which already has the finished web interface. The unfinished commit has the migration
`2026_12_26_000008_add_user_security.rs` in the three apps (its registration has to be checked), the store and auth functions,
and the start of `web/tests/account_security_test.rs`. Nothing was compiled by the reviewer.

Left: steps 1 to 6 to finish and test, and the web screens of step 7. The desktop and Android screens come after 028 and 029 are
in the release branch. `alex` / `alex123` must keep working and is never locked.

## Bringing a lane into the release branch

`python plans/handoff/groupadd.py NEW_BRANCH GROUPS_FILE` builds joined commits on top of `release/v0.17.0` without touching the
working tree (example of a groups file: `g-web.txt`). Never merge a lane. Then test the three apps, push, and
write the text of the PR with `plans/handoff/prbody.sh`. The PR has 80 commits and must end with 90 to 95.

## After the three lanes

1. Password screens of desktop and Android; then plans 020, 019 and 016, one at a time.
2. New screenshots of the three apps in `README.md` and in `site/public/images`, with the Blender films only, never the owner's
   library. A demo library is in `C:/DoClip` (user `demo`; temporary).
3. Release: `docs/release-workflow.md`. The Android key is in the owner's `.doclip` folder: never print or commit its password.
4. The owner tests the signed APK on a phone: update, download on the device, cut with sound.
5. Clean up: worktrees, `advisor/*`, `grouped/*` and `backup/*` branches, `C:/DoClip`.
