# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
Each line is one change linked to its commit (see `.agents/rules/changelog.md`).

## [Unreleased]

## [0.20.5] - 2027-01-01

### Added

- **media:** Auto-discover bundled ffmpeg, ffprobe and yt-dlp ahead of system PATH ([2d8028f](https://github.com/AlexGalhardo/doclip/commit/2d8028fd465623563348b5b5e644209a97ee16b7))
- **packaging:** Bundle ffmpeg, ffprobe and yt-dlp in default desktop releases ([e868eac](https://github.com/AlexGalhardo/doclip/commit/e868eac91c2b982fc0c46ab0d3568254e6affd39))

## [0.20.4] - 2027-01-01

### Added

- **ui:** Add Report on GitHub issue action to all error and warning toasts ([aede3de](https://github.com/AlexGalhardo/doclip/commit/aede3de31c6d97a3a30890605f80e64984587bda))
- **ui:** Align Licenses screen layout with Toolsusy across desktop and web ([1f8136e](https://github.com/AlexGalhardo/doclip/commit/1f8136eaa55b479444bede827d0aeef059ad21cc))

### Fixed

- **media:** Verify ffmpeg on download failure instead of pre-flighting every playlist item ([d220d20](https://github.com/AlexGalhardo/doclip/commit/d220d203327ad98e5688fe1c0494f0ea959a10e5))
- **media:** Verify runnable ffmpeg, enrich yt-dlp PATH and recover unmerged download outputs ([dc21eeb](https://github.com/AlexGalhardo/doclip/commit/dc21eeba5831f99b5aa98e45a577f5748cf8305c))

## [0.20.3] - 2027-01-01

### Fixed

- **desktop:** Enable in-app self-update on macOS and Linux with SHA-256 verification ([fb02218](https://github.com/AlexGalhardo/doclip/commit/fb02218e822bfe78eb32d8a9bbb7b1bb8c0d22d5))

## [0.20.2] - 2027-01-01

### Added

- **desktop:** Add top-right fullscreen toggle across all screens and fix library play resume ([0adba83](https://github.com/AlexGalhardo/doclip/commit/0adba83e681d55e1d7065afb2c6f91f1ba9cd5cc))

### Fixed

- **desktop:** Add native macOS CoreAudio playback and stabilize video stream decoding ([d31ddd7](https://github.com/AlexGalhardo/doclip/commit/d31ddd71b796e328c4d72b633e466fce2fba6aa7))
- **packaging:** Read macOS app bundle version from Cargo.toml ([b7b42fd](https://github.com/AlexGalhardo/doclip/commit/b7b42fd2741544f2ef7583dad60b0fb82990c42d))
- **desktop:** Gate AUDIO_RING_BUFS constant to Windows and macOS ([1fc8afa](https://github.com/AlexGalhardo/doclip/commit/1fc8afab6a4aaddb447f250ea2785a810c685794))

### Security

- **security:** Update zbus and zgvariant for RUSTSEC-2026-0751 and RUSTSEC-2026-0752 ([d76c789](https://github.com/AlexGalhardo/doclip/commit/d76c789c11cb8090e9591d5df4df4bf2d42a707f))

## [0.20.1] - 2026-12-30

### Added

- **desktop:** Add 1-click whisper-cli installer in Transcribe and Settings ([c2688f4](https://github.com/AlexGalhardo/doclip/commit/c2688f486c85ac04dae08766c1df270aa7174b31))
- **web:** Add 1-click whisper-cli install endpoint and Transcribe action ([4688f0f](https://github.com/AlexGalhardo/doclip/commit/4688f0f8a9b2687b40943d6bcae5abb2a2d690f4))

### Fixed

- **transcribe:** Add SHA-256 verified auto-installer for whisper-cli ([e95fe5e](https://github.com/AlexGalhardo/doclip/commit/e95fe5e113670a4c99cafb634b67ebd27a2a73fa))
- **site:** Display full hero workbench screenshots without horizontal cropping ([5b1555b](https://github.com/AlexGalhardo/doclip/commit/5b1555b0afc2f682dcb933a6fc497015193c54b6))

## [0.20.0] - 2026-12-30

### Added

- **media:** Add shared FFmpeg media converter, Whisper transcription engine and licenses registry ([b8ec9f4](https://github.com/AlexGalhardo/doclip/commit/b8ec9f4fdfa734489984860b24190066256c529d))
- **web:** Add Convert, Transcribe, Licenses, Report Bug pages, Go Back header and ecosystem links ([e6bbb18](https://github.com/AlexGalhardo/doclip/commit/e6bbb187649b8c3f8ee5bb8e47e1c2dce94b3d64))
- **desktop:** Add Convert, Transcribe, Licenses, Report Bug views, Go Back nav and ecosystem sidebar ([9ce9f68](https://github.com/AlexGalhardo/doclip/commit/9ce9f68a5c02097d00a96d3493c0fedda73a7a07))
- **mobile:** Add Convert, Transcribe, Licenses, Report Bug screens, Go Back nav and ecosystem links ([89b67ad](https://github.com/AlexGalhardo/doclip/commit/89b67ade2fcdc2d910ac68b35aef63209ebb8d84))

## [0.19.0] - 2026-12-29

### Added

- **download:** Support 26 additional sites and any public video webpage ([bf36da6](https://github.com/AlexGalhardo/doclip/commit/bf36da603ae2b094de2015f57043baebfc2431d0))
- **media:** Add section downloads, SponsorBlock, rate/proxy controls, item selection, URL dedup and GIF export ([121b526](https://github.com/AlexGalhardo/doclip/commit/121b526ac37ca33bbefd02f2d06474461dacb2d7))
- **export:** Export history in 5 formats and playlists/artists in zip and rar ([1ddf1f6](https://github.com/AlexGalhardo/doclip/commit/1ddf1f6cc08573da061cd1a47b339f8d423d019c))
- **cli:** Add complete doclip CLI for downloads, editing, splits, GIF, playlists and exports ([1611c45](https://github.com/AlexGalhardo/doclip/commit/1611c456cd321e3b2db6d20f1ec0d22f6a1590b8))
- **installer:** Upgrade Windows installer to Inno Setup 7.1.1 with doclip CLI and localhost audit ([66054c3](https://github.com/AlexGalhardo/doclip/commit/66054c38e8e616e7502507154427604c8a21157b))
- **media:** Allow 3h videos, show download size previews and cap manual-only categories at 100 ([8877f18](https://github.com/AlexGalhardo/doclip/commit/8877f18d4b519645aca1b1be39f348da049aaed5))

### Fixed

- **i18n:** Update download link placeholder for 31+ sites and any video page ([365dbdd](https://github.com/AlexGalhardo/doclip/commit/365dbddce12c2f0f7156458c6ad7ab3e01c942cd))
- **cli:** Honor --name, --playlist and --category when extracting audio from asset ID ([7ea6858](https://github.com/AlexGalhardo/doclip/commit/7ea685810100d45f3df7bd2fefa5dc481cac4265))
- **mobile:** Add automatic YouTube bot-gate fallback and fresh upstream yt-dlp bundling ([bb7b4b8](https://github.com/AlexGalhardo/doclip/commit/bb7b4b816609da4b7f0a7dcd616c9575aff39288))
- **desktop:** Add a11y labels, localize uncategorized clips and refresh views on navigation ([70c3c5d](https://github.com/AlexGalhardo/doclip/commit/70c3c5de621c54eb18b0ee8b0f8b6768713fec60))

### Security

- **security:** Update zbus and zvariant to resolve RUSTSEC-2026-0740 and RUSTSEC-2026-0741 ([b80920e](https://github.com/AlexGalhardo/doclip/commit/b80920ece2dc29d51813b4fa437a33b3ec080bc9))

## [0.18.1] - 2026-12-27

### Added

- **domain:** Group nested playlists under artist folders and aggregate parent scope ([a61c064](https://github.com/AlexGalhardo/doclip/commit/a61c064ccf67dde7b7517b9a9d2eca1424aed380))
- **desktop:** Move categories above playlists and add artist folder accordion ([c8d570d](https://github.com/AlexGalhardo/doclip/commit/c8d570d620ee9e0546e667c58dc093ec593bb490))
- **web:** Move categories above playlists and add artist folder accordion ([86a3dc5](https://github.com/AlexGalhardo/doclip/commit/86a3dc5feca50da75a646bf57dea680e6c6b5719))
- **mobile:** Show aggregated clips when selecting an artist parent folder ([02a4b84](https://github.com/AlexGalhardo/doclip/commit/02a4b84f6abccab563f8f025b3e431448f2e19f2))

## [0.18.0] - 2026-12-27

### Added

- **learn:** Explain video, audio and subtitle formats, with a subtitle tutorial, in English, Portuguese and Spanish ([8ff169a](https://github.com/AlexGalhardo/doclip/commit/8ff169a6fc6110ba479c139b37483aedc5d25f99))
- **desktop:** Add the Learn screen about video, audio and subtitle formats to the sidebar ([6614727](https://github.com/AlexGalhardo/doclip/commit/661472745cc6b0d1da544dfff6a1979b268bf108))
- **web:** Add the Learn page about video, audio and subtitle formats to the sidebar ([6d08e59](https://github.com/AlexGalhardo/doclip/commit/6d08e59f965345539a622a9e8b58f70e68e988ae))
- **mobile:** Add the Learn screen about video, audio and subtitle formats to Settings ([1f5e8c4](https://github.com/AlexGalhardo/doclip/commit/1f5e8c431c10e5f7303928407dc0bf7bf8b17632))
- **desktop:** Add a Repeat button that plays the same video or audio again ([0c11593](https://github.com/AlexGalhardo/doclip/commit/0c11593a27e3b7d5c7f46094db63444717b7acb6))
- **web:** Add a Repeat button that plays the same video or audio again ([3dfa42b](https://github.com/AlexGalhardo/doclip/commit/3dfa42b4363935f27d11c1020d94ce3ba794dd95))
- **mobile:** Add a Repeat button that plays the same video or audio again ([07b9e4f](https://github.com/AlexGalhardo/doclip/commit/07b9e4f6ff7ac0242184b409c8c8ffa245c19735))

### Fixed

- **mobile:** Leave Settings with the back button after visiting the Changelog ([3bd1eb7](https://github.com/AlexGalhardo/doclip/commit/3bd1eb78a50b21fbe936c0a91c89ee978368abde))

## [0.17.1] - 2026-12-27

### Fixed

- **media:** Unwrap Windows Scoop shims and NTFS junctions under RedirectionGuard ([e12cae5](https://github.com/AlexGalhardo/doclip/commit/e12cae5bf50ab272f319b95fcf5da06f2258cb39))
- **ui:** Rename sidebar Assistants entry to Agents ([5d3bf41](https://github.com/AlexGalhardo/doclip/commit/5d3bf41352c60145dc9d846765c857cc87fcc3a5))

## [0.17.0] - 2026-12-27

### Added

- **design:** Add one set of colors, sizes and spacing for the three apps ([79157f6](https://github.com/AlexGalhardo/doclip/commit/79157f690f5e3c867e7f9ae926c1b7de376ed38b))
- **web:** Rebuild the web interface in the new design ([b842793](https://github.com/AlexGalhardo/doclip/commit/b842793dfbc65ca6703eff86843f40f36829f58b))
- **ui:** Rebuild the desktop interface in the new design, joining Home and Library ([09e1c00](https://github.com/AlexGalhardo/doclip/commit/09e1c00c8fa99c2992a704f3bb3b13cd948d3d2b))
- **rpa:** Add Windows UI Automation QA robot for DoClip desktop ([db73e49](https://github.com/AlexGalhardo/doclip/commit/db73e4964f74c6d69afdece9e23463a2d4a0c0c6))
- **web:** Change your password and get new backup codes, ending other sessions ([8442f47](https://github.com/AlexGalhardo/doclip/commit/8442f47023ffd4221b92f7f21397b9d954544bd8))
- **web:** Reach the bottom of the window in every screen and simplify the sign-in and the sidebar ([c96c1b0](https://github.com/AlexGalhardo/doclip/commit/c96c1b029db76e649c3bef16e1354f0fe15b8d0b))
- **mobile:** Rebuild the Android interface in the new design with five tabs and bottom sheets ([beab626](https://github.com/AlexGalhardo/doclip/commit/beab626d3901350f2e4e94c59c6cf6644c808212))
- **mcp:** Download whole YouTube playlists and channels in parallel, with MP3 encoded once ([452db70](https://github.com/AlexGalhardo/doclip/commit/452db7065031a471a9054a70e18815c9d71859df))
- **media:** Download Reddit posts without cookies, try cookies last and auto-update managed yt-dlp ([001709f](https://github.com/AlexGalhardo/doclip/commit/001709f23d41dbb823dd160409c7bf2ec118f3b9))
- **media:** Cancel downloads, quality selector, 11 formats, HLS/DASH, and subtitles ([df636ff](https://github.com/AlexGalhardo/doclip/commit/df636ffc42641ddd48e9a5cc5441c8bb971fef7e))
- **ui:** Add live GitHub Releases changelog, Login title, and desktop a11y/RPA fixes ([ed9605a](https://github.com/AlexGalhardo/doclip/commit/ed9605a38d5c19a987efb9e8c1039478d4ddbaaf))

### Changed

- **auth:** Create your own account on first run, with no ready-made one ([558eb0b](https://github.com/AlexGalhardo/doclip/commit/558eb0b26aac8835a753c321cacf2b0e33a668db))

### Fixed

- **mobile:** Start on-device downloads instead of running out of memory ([afdb9f5](https://github.com/AlexGalhardo/doclip/commit/afdb9f50c6372674401b97879dc600911e48fa62))
- **mobile:** Refresh the built-in yt-dlp after an app update and undo an update that fails ([a1a4214](https://github.com/AlexGalhardo/doclip/commit/a1a4214906ef613b8f4e5b915c1fa1004aeacc4a))
- **mobile:** Keep accents and other alphabets in downloaded file names ([5a412cf](https://github.com/AlexGalhardo/doclip/commit/5a412cfcf1104265c55610f1990c5a27141e34b1))
- **mobile:** Keep the app open after renaming, moving or deleting an item ([a186f5e](https://github.com/AlexGalhardo/doclip/commit/a186f5e0e81d61e5f6d974f045173feaeb2869a5))
- **mobile:** Run one download at a time and save it in the folder and category chosen for it ([fab41bc](https://github.com/AlexGalhardo/doclip/commit/fab41bcbf4a4431289ac32ae319f4fd3ec765cf4))
- **mobile:** Say that compression needs FFmpeg instead of marking items as compressed ([42f02ad](https://github.com/AlexGalhardo/doclip/commit/42f02add5005cf1dab644f6058ddd85943e7c35b))
- **mobile:** Stay logged in while the app is in use and turn deletion off again on logout ([e48dc63](https://github.com/AlexGalhardo/doclip/commit/e48dc632a8ffa578f74eafa8b95dae403774dfc2))
- **mobile:** Start cuts on a clean frame, with their sound and the rotation of the video ([de5ee90](https://github.com/AlexGalhardo/doclip/commit/de5ee903eba43941149190e30cf1eb52e2c7508f))
- **mobile:** Refuse audio that is not MP3 and delete the private copies of picked videos ([c6e5b77](https://github.com/AlexGalhardo/doclip/commit/c6e5b774bc12ecdcc4ed8932c6523d597b45fc6b))
- **mobile:** Show drawn icons instead of empty boxes and center the playlist covers ([c881087](https://github.com/AlexGalhardo/doclip/commit/c881087fad431060bd14ac9be56aec2ca30bde13))
- **mobile:** Take video posters after the black opening instead of from it ([8255c24](https://github.com/AlexGalhardo/doclip/commit/8255c244c5f3a3027635409b8f176fe8ca6f38f2))
- **mobile:** Drop other brands and internal tools from the screen titles and the menu ([477bc2d](https://github.com/AlexGalhardo/doclip/commit/477bc2df2b1f505e78c71801669cf5d93b5c758f))
- **mobile:** Say why an item could not be deleted, compressed or moved to another category ([0d238ea](https://github.com/AlexGalhardo/doclip/commit/0d238ea39eb22da49e76da7d0a64fd3ed9c40838))
- **mobile:** Sign every apk with the same certificate, so updates never ask to uninstall ([8f75078](https://github.com/AlexGalhardo/doclip/commit/8f75078875897677c7e6d8ffe0be6eae80f20e4d))
- **mobile:** Ship an optimized build of the android app instead of a debug one ([430825e](https://github.com/AlexGalhardo/doclip/commit/430825e6e87c93a1d53467d804a0e45d0e8892f1))
- **downloads:** Save clips whose name or folder has accents on Windows ([94134d3](https://github.com/AlexGalhardo/doclip/commit/94134d3ce5e7880b007a2b6801eba1a09ef274f5))
- **downloads:** Refuse live and scheduled streams instead of recording until the disk is full ([45a0005](https://github.com/AlexGalhardo/doclip/commit/45a0005a88f5afc60ad834dbae481ab58516b974))
- **downloads:** Accept a video of exactly 2 hours and show 100% only when the clip is ready ([a901bd7](https://github.com/AlexGalhardo/doclip/commit/a901bd750a6cb679d14efc1ae441a8d1fa64e64e))
- **library:** Keep subfolders and their clips when the parent folder is renamed ([d418584](https://github.com/AlexGalhardo/doclip/commit/d4185848446aa2a184795fd66daa75ccd7f470fb))
- **library:** Refuse to delete a folder that still has subfolders ([c383922](https://github.com/AlexGalhardo/doclip/commit/c383922caef8b7e2b2058407496c3cbe02790eb5))
- **library:** Keep an item listed when its file cannot be deleted ([33d88b9](https://github.com/AlexGalhardo/doclip/commit/33d88b92da9b5edbcbf8cc1e8ab3bc654e3e709f))
- **library:** Count the files of a subfolder once in the total disk usage ([535b731](https://github.com/AlexGalhardo/doclip/commit/535b731877001b7f6460294e7b4762782b748a2a))
- **library:** Give every clip its own poster image ([71e897a](https://github.com/AlexGalhardo/doclip/commit/71e897a3e1ea66f284c81db90f86fcecf1bd4211))
- **library:** Stop compressing split parts and extracted MP3s a second time ([fedbc5f](https://github.com/AlexGalhardo/doclip/commit/fedbc5fb3a853b1ad88952006dfb3aa5a7c36980))
- **editor:** Check the names of parts and imports before converting the video ([646b1ef](https://github.com/AlexGalhardo/doclip/commit/646b1efda0d038d405664dee42d23deb8f28327e))
- **library:** Remove link previews older than a day and the files of a clip that was not saved ([ffdf009](https://github.com/AlexGalhardo/doclip/commit/ffdf0090b8811ff87e83b667ca913539f9cd7968))
- **library:** Never delete clips or posters that still belong to another folder or clip ([d0b5cca](https://github.com/AlexGalhardo/doclip/commit/d0b5cca18a68cd90dfe8b8264b65b07cdbe7f562))
- **settings:** Show a monitored folder only when DoClip looks for builds in one ([a9f66f0](https://github.com/AlexGalhardo/doclip/commit/a9f66f05aaccc45c275190417c83c429af1eedba))
- **library:** Never damage the original in a compression and ignore unfinished files in a scan ([591826c](https://github.com/AlexGalhardo/doclip/commit/591826c75d21562cfeffb23a52669e6ddd0b72c3))
- **library:** Keep new libraries in the user folder when the app folder is read-only ([0bf8fb5](https://github.com/AlexGalhardo/doclip/commit/0bf8fb5cef879a38ae9742982c57f31a8c0b0fd2))
- **desktop:** Say why DoClip could not start instead of closing silently ([d7686a4](https://github.com/AlexGalhardo/doclip/commit/d7686a40704187dd3555601b907bf87147a80523))
- **library:** Find the clips again after the library folder is moved ([46f90c6](https://github.com/AlexGalhardo/doclip/commit/46f90c6ad1f80d08708ff27e4b1938b0cbe6a565))
- **downloads:** Find the yt-dlp and FFmpeg that Homebrew installs on macOS ([3593eca](https://github.com/AlexGalhardo/doclip/commit/3593eca90f4f5a12498c82485879711413de22f5))
- **web:** Keep the playlist selected in manage library and confirm before deleting ([2240bed](https://github.com/AlexGalhardo/doclip/commit/2240bed903d31b8debd765aff6ba92a6e42b515c))
- **web:** Show the current name and folder of a clip right after it is edited ([5c0a61a](https://github.com/AlexGalhardo/doclip/commit/5c0a61a89ebbe4c0ad23f2a472623596fa36926c))
- **web:** Keep the filters of the home screen when a link from history was opened ([4d17447](https://github.com/AlexGalhardo/doclip/commit/4d17447c48daee98a4c3cca7a690f37f746ec936))
- **web:** Turn delete protection back on after signing out ([c8aa97f](https://github.com/AlexGalhardo/doclip/commit/c8aa97f6e3a301cfcb8c8b2435fe3a308f250ad2))
- **web:** Show a new playlist cover right after it is uploaded ([207be46](https://github.com/AlexGalhardo/doclip/commit/207be460516af08ad5a55907d27e75ca7be9cd4a))
- **mcp:** Refuse arguments of the wrong type and accept http bodies that arrive late ([4e5e1b6](https://github.com/AlexGalhardo/doclip/commit/4e5e1b6b73cc1ce6391718d6b1450f3ce1999d95))
- **mcp:** Trim with only a start or an end and keep the category of a renamed clip ([4966c53](https://github.com/AlexGalhardo/doclip/commit/4966c533c96df62bf703f1a529ebe1992d99add0))
- **mcp:** Ask for confirmation before deleting a playlist folder from disk ([9492f29](https://github.com/AlexGalhardo/doclip/commit/9492f29ddaa803c1a605e1383770e9a44073eabd))
- **mcp:** Refuse unknown arguments and answer notifications and event streams by the protocol ([29a3ba2](https://github.com/AlexGalhardo/doclip/commit/29a3ba2075dcb231c84904c553a93e93b2c68b9a))
- **web:** Close the delete dialogs with esc, with the clip count and a warning about subfolders ([2298d38](https://github.com/AlexGalhardo/doclip/commit/2298d387296f0bb3fc170d81fa5e86e160cb7932))
- **web:** Keep uploads and posters next to the database chosen at startup ([a307dd8](https://github.com/AlexGalhardo/doclip/commit/a307dd82341fd7be6a85e54e81ec762edf86cb29))
- **web:** Show an error page instead of an empty library when it cannot be read ([35d1609](https://github.com/AlexGalhardo/doclip/commit/35d16094df91fe7dfcbf9ada976716e736f8efea))
- **web:** Refuse a clip name that is taken before a download, edit, split or upload starts ([8dfd54f](https://github.com/AlexGalhardo/doclip/commit/8dfd54fa45a3a423faa4cf77df26d626687a7411))
- **web:** Finish compressing and extracting MP3 after the browser tab is closed ([68bd669](https://github.com/AlexGalhardo/doclip/commit/68bd669880b11590655fea39521eabb80772dbb0))
- **settings:** Keep the saved preferences when they cannot be read before a change ([8bf88f4](https://github.com/AlexGalhardo/doclip/commit/8bf88f485bdbcefd414ebdf851e98c54c69017e8))
- **desktop:** Show the volume, folder, open and play icons on the players ([70e5b7e](https://github.com/AlexGalhardo/doclip/commit/70e5b7ee986a797da802408eb9cf9c833495dd31))
- **desktop:** Keep the window responsive while checking for updates and scanning a folder ([e780ee9](https://github.com/AlexGalhardo/doclip/commit/e780ee940b45818d1172f3e0e558ec59681674a2))
- **editor:** Stop and say so when a video cannot be played, instead of restarting it forever ([bb04f8b](https://github.com/AlexGalhardo/doclip/commit/bb04f8bc3916cf3c6b27c288b49976199e60492f))
- **editor:** Show the picture of the local video that was picked ([31f416d](https://github.com/AlexGalhardo/doclip/commit/31f416dcbcfb68e84a8bbe74feecddf3eea153ac))
- **library:** Choose posters that show the video instead of a black intro ([cdac813](https://github.com/AlexGalhardo/doclip/commit/cdac8133020481d60d32a4e30279333951d6adda))
- **web:** Say why an action failed and cut videos at the exact time chosen ([3116138](https://github.com/AlexGalhardo/doclip/commit/311613858d0a04f8c77331a3344aa7eda3def98c))
- **mobile:** Keep the 60-second player in view, submit auth on Enter and show paused floating video ([7e2ceaf](https://github.com/AlexGalhardo/doclip/commit/7e2ceafc86bb5d5f5d3da81c6a87219db7e02dbe))
- **media:** Isolate parallel temp files and close ffmpeg stdin ([3e5a025](https://github.com/AlexGalhardo/doclip/commit/3e5a02514670362228aee6d5f9cfaab687bd7dee))
- **ui:** Add accessibility labels and placeholders for desktop UI automation ([99b1c6f](https://github.com/AlexGalhardo/doclip/commit/99b1c6f0bfa609eb882cc332f65b3006338da617))
- **rpa:** Handle first-run account creation and DOCLIP_DESKTOP_EXE override ([24c5a48](https://github.com/AlexGalhardo/doclip/commit/24c5a48ef700666ecf5384f58309b566595d3acf))

### Security

- **mobile:** Keep the app's data closed to debuggers and refuse plain http ([88e99d3](https://github.com/AlexGalhardo/doclip/commit/88e99d351d6bf8f1be55528bc62b63c44e29b497))
- **security:** Start programs by their full path and never from the app folder or a shell ([2edb2b7](https://github.com/AlexGalhardo/doclip/commit/2edb2b7bcfa83bafae6d292ba27413a57825b172))
- **security:** Only download from the supported sites ([054dd0b](https://github.com/AlexGalhardo/doclip/commit/054dd0b128e460b5700fa5f148d5c98e90797f7b))
- **security:** Check yt-dlp against its published SHA-256 before installing it ([0833980](https://github.com/AlexGalhardo/doclip/commit/083398045203c924a7532c0bb5b0c2831740776b))
- **security:** Stop running yt-dlp and FFmpeg found beside the app ([ca430f3](https://github.com/AlexGalhardo/doclip/commit/ca430f3f27b9bda2d30032f544f35c20ac2fe295))
- **mcp:** Refuse http requests that come from web pages ([db507e3](https://github.com/AlexGalhardo/doclip/commit/db507e3d139b3078a7715682e7e0a6a33f0e44ce))
- **web:** Show an error instead of skipping the second factor when accounts cannot be read ([2f2b1be](https://github.com/AlexGalhardo/doclip/commit/2f2b1be04e0e9ea1e6240ff29956c29335c7ff41))
- **security:** Harden password hashing, single-use 2FA codes, login backoff and recovery ([e41bfda](https://github.com/AlexGalhardo/doclip/commit/e41bfdaf2fb8f7d178c978e5f4661c1f3357c54c))

## [0.16.0] - 2026-12-22

### Added

- **update:** Update in the app on Windows: download with 0-100% progress, verify size and SHA-256, install and reopen ([b6ca288](https://github.com/AlexGalhardo/doclip/commit/b6ca2889da4a226d3d63a517c298e96137266df6))

### Changed

- **ui:** The update notice is a single pulsing **Update to X.Y.Z** button ([b6ca288](https://github.com/AlexGalhardo/doclip/commit/b6ca2889da4a226d3d63a517c298e96137266df6))
- **ui:** Wider sidebar on ultrawide screens that fits any window size without scrolling ([b6ca288](https://github.com/AlexGalhardo/doclip/commit/b6ca2889da4a226d3d63a517c298e96137266df6))
- **web:** The server binds `127.0.0.1` by default (`DOCLIP_HOST` or `--host` to change it) ([b6ca288](https://github.com/AlexGalhardo/doclip/commit/b6ca2889da4a226d3d63a517c298e96137266df6))

### Security

- **web:** Never send the saved password or username to the login page (change your password if the 0.15.0 web server ran on an untrusted network) ([b6ca288](https://github.com/AlexGalhardo/doclip/commit/b6ca2889da4a226d3d63a517c298e96137266df6))
- **web:** Require a signed-in session and CSRF token on `/api/v1/*` and the media routes ([b6ca288](https://github.com/AlexGalhardo/doclip/commit/b6ca2889da4a226d3d63a517c298e96137266df6))
- **auth:** Require the current password to enable 2FA and never overwrite an active secret ([b6ca288](https://github.com/AlexGalhardo/doclip/commit/b6ca2889da4a226d3d63a517c298e96137266df6))
- **auth:** Create accounts and sign in with the default password only from the computer running the server ([b6ca288](https://github.com/AlexGalhardo/doclip/commit/b6ca2889da4a226d3d63a517c298e96137266df6))

## [0.15.0] - 2026-12-22

### Added

- **auth:** Opt-in **Remember username & password**, encrypted on the device with AES-256-GCM ([2331734](https://github.com/AlexGalhardo/doclip/commit/2331734198670af602035c7ab909d8f78663f4c0))
- **auth:** Offline two-factor authentication (TOTP) with QR code and backup codes on desktop, web and Android ([2331734](https://github.com/AlexGalhardo/doclip/commit/2331734198670af602035c7ab909d8f78663f4c0))

### Changed

- **login:** Login starts empty instead of prefilled with `alex` ([2331734](https://github.com/AlexGalhardo/doclip/commit/2331734198670af602035c7ab909d8f78663f4c0))
- **ui:** Layout tuned for 1366×768 screens, keeping the three studio columns visible ([2331734](https://github.com/AlexGalhardo/doclip/commit/2331734198670af602035c7ab909d8f78663f4c0))

### Fixed

- **ui:** Clipped category header and wrapping preview timestamp in the Library ([2331734](https://github.com/AlexGalhardo/doclip/commit/2331734198670af602035c7ab909d8f78663f4c0))
- **auth:** Keep 2FA optional and off by default for signed-in accounts, and pin the macOS 15 CI runner ([5194df5](https://github.com/AlexGalhardo/doclip/commit/5194df5718d04655860f977b0f0b4b57c6be39d3))

## [0.14.0] - 2026-12-22

### Added

- **mcp:** Full feature parity in the MCP server: 25 tools and 4 live resources ([5586a7a](https://github.com/AlexGalhardo/doclip/commit/5586a7af8d2f7c12346345044e2eda8be75b9ef3))
- **player:** Mini player that keeps playing while you use other screens ([6d12d4c](https://github.com/AlexGalhardo/doclip/commit/6d12d4cf68b79ed3ed640640a3ea886c32aa2883))
- **player:** Draggable volume, seek bar and real fullscreen on every target ([6d12d4c](https://github.com/AlexGalhardo/doclip/commit/6d12d4cf68b79ed3ed640640a3ea886c32aa2883))
- **settings:** Accent color choice ([6d12d4c](https://github.com/AlexGalhardo/doclip/commit/6d12d4cf68b79ed3ed640640a3ea886c32aa2883))
- **studio:** Redesigned Edit Video, 60 Seconds and History with a library picker and thumbnail timeline ([6d12d4c](https://github.com/AlexGalhardo/doclip/commit/6d12d4cf68b79ed3ed640640a3ea886c32aa2883))
- **ui:** Ultrawide layout with three-column download screens ([6d12d4c](https://github.com/AlexGalhardo/doclip/commit/6d12d4cf68b79ed3ed640640a3ea886c32aa2883))
- **download:** Automatic retry on HTTP 403 ([6d12d4c](https://github.com/AlexGalhardo/doclip/commit/6d12d4cf68b79ed3ed640640a3ea886c32aa2883))
- **errors:** Sanitized, de-duplicated error reports as GitHub issues ([6d12d4c](https://github.com/AlexGalhardo/doclip/commit/6d12d4cf68b79ed3ed640640a3ea886c32aa2883))

### Changed

- **media:** Duration ceiling raised from 10 minutes to 2 hours ([6d12d4c](https://github.com/AlexGalhardo/doclip/commit/6d12d4cf68b79ed3ed640640a3ea886c32aa2883))
- **ui:** The window title shows the version, with a 1024×600 minimum window ([6d12d4c](https://github.com/AlexGalhardo/doclip/commit/6d12d4cf68b79ed3ed640640a3ea886c32aa2883))
- **library:** Wider preview in Library and Home ([6d12d4c](https://github.com/AlexGalhardo/doclip/commit/6d12d4cf68b79ed3ed640640a3ea886c32aa2883))

### Removed

- **player:** Fixed skip buttons (±5s on video, ±10s on audio) ([6d12d4c](https://github.com/AlexGalhardo/doclip/commit/6d12d4cf68b79ed3ed640640a3ea886c32aa2883))

### Fixed

- **mobile:** The app no longer crashes on first launch at the signup screen ([6d12d4c](https://github.com/AlexGalhardo/doclip/commit/6d12d4cf68b79ed3ed640640a3ea886c32aa2883))
- **mobile:** Refuse a download with an existing name instead of overwriting it ([6d12d4c](https://github.com/AlexGalhardo/doclip/commit/6d12d4cf68b79ed3ed640640a3ea886c32aa2883))
- **editor:** Refuse audio files and a trim end past the video in editing and 60s splitting ([6d12d4c](https://github.com/AlexGalhardo/doclip/commit/6d12d4cf68b79ed3ed640640a3ea886c32aa2883))
- **editor:** Accept the default end time when `MM:SS` rounds up ([6d12d4c](https://github.com/AlexGalhardo/doclip/commit/6d12d4cf68b79ed3ed640640a3ea886c32aa2883))
- **media:** Retry deleting or renaming while the file is still in use after playback ([6d12d4c](https://github.com/AlexGalhardo/doclip/commit/6d12d4cf68b79ed3ed640640a3ea886c32aa2883))
- **media:** Remove the parts already written when a 60s split fails ([6d12d4c](https://github.com/AlexGalhardo/doclip/commit/6d12d4cf68b79ed3ed640640a3ea886c32aa2883))
- **player:** Keep video in sync with audio on long files ([6d12d4c](https://github.com/AlexGalhardo/doclip/commit/6d12d4cf68b79ed3ed640640a3ea886c32aa2883))
- **auth:** Auto-logout no longer fires while media is playing ([6d12d4c](https://github.com/AlexGalhardo/doclip/commit/6d12d4cf68b79ed3ed640640a3ea886c32aa2883))
- **web:** Dark styles follow the app theme instead of the operating system ([6d12d4c](https://github.com/AlexGalhardo/doclip/commit/6d12d4cf68b79ed3ed640640a3ea886c32aa2883))
- **web:** Answer on the address the server prints ([6d12d4c](https://github.com/AlexGalhardo/doclip/commit/6d12d4cf68b79ed3ed640640a3ea886c32aa2883))
- **web:** Save the asset after a background download ([6d12d4c](https://github.com/AlexGalhardo/doclip/commit/6d12d4cf68b79ed3ed640640a3ea886c32aa2883))

## [0.13.0] - 2026-12-21

### Added

- **ui:** Detect the monitor and adapt fonts, sidebar and panels to it ([1fb6981](https://github.com/AlexGalhardo/doclip/commit/1fb6981cebc2d3c1cba9e0a1db53c4778d323400))

### Changed

- **library:** The preview panel is always on, without the Now Playing footer ([1fb6981](https://github.com/AlexGalhardo/doclip/commit/1fb6981cebc2d3c1cba9e0a1db53c4778d323400))
- **ui:** Sidebar about 20% narrower ([1fb6981](https://github.com/AlexGalhardo/doclip/commit/1fb6981cebc2d3c1cba9e0a1db53c4778d323400))
- **ui:** Slightly rounded corners on desktop, web and mobile ([1fb6981](https://github.com/AlexGalhardo/doclip/commit/1fb6981cebc2d3c1cba9e0a1db53c4778d323400))
- **auth:** Narrower Login, Create Account and Recover screens, with a cleaner user card ([934fdc1](https://github.com/AlexGalhardo/doclip/commit/934fdc18d4aeaab4ef0d8d3e1569a3ced574ccfb))
- **library:** Rebuilt Library layout for 1366×768 ([934fdc1](https://github.com/AlexGalhardo/doclip/commit/934fdc18d4aeaab4ef0d8d3e1569a3ced574ccfb))

### Removed

- **vault:** Pre-created personal `exports/` folders on fresh installs ([934fdc1](https://github.com/AlexGalhardo/doclip/commit/934fdc18d4aeaab4ef0d8d3e1569a3ced574ccfb))

### Fixed

- **audio:** MP3 playback no longer fails with `waveOutOpen code 2` ([1fb6981](https://github.com/AlexGalhardo/doclip/commit/1fb6981cebc2d3c1cba9e0a1db53c4778d323400))
- **desktop:** **Upload Video/Audio** no longer closes the app ([1fb6981](https://github.com/AlexGalhardo/doclip/commit/1fb6981cebc2d3c1cba9e0a1db53c4778d323400))
- **site:** Download buttons no longer return 404 ([1fb6981](https://github.com/AlexGalhardo/doclip/commit/1fb6981cebc2d3c1cba9e0a1db53c4778d323400))
- **library:** Switching playlists resets the category filter and updates the preview ([934fdc1](https://github.com/AlexGalhardo/doclip/commit/934fdc18d4aeaab4ef0d8d3e1569a3ced574ccfb))

## [0.12.0] - 2026-12-21

### Added

- **library:** Library with playlists, filters and tracklist on desktop, web and mobile ([e7a9bdd](https://github.com/AlexGalhardo/doclip/commit/e7a9bdd3d723af9423ba0a11bcadb46b73cc6870))
- **library:** Manage playlists and categories: rename, move and transfer items ([e7a9bdd](https://github.com/AlexGalhardo/doclip/commit/e7a9bdd3d723af9423ba0a11bcadb46b73cc6870))
- **library:** Live video preview ([dec0d72](https://github.com/AlexGalhardo/doclip/commit/dec0d72f74b7f0ba10d11a7deb2572b3d478da59))
- **library:** Playlist cover images ([dec0d72](https://github.com/AlexGalhardo/doclip/commit/dec0d72f74b7f0ba10d11a7deb2572b3d478da59))
- **media:** Upload local video and audio, with automatic compression and a **Compress Videos** button ([dec0d72](https://github.com/AlexGalhardo/doclip/commit/dec0d72f74b7f0ba10d11a7deb2572b3d478da59))
- **update:** Check GitHub for new releases and show an alert in the sidebar ([dec0d72](https://github.com/AlexGalhardo/doclip/commit/dec0d72f74b7f0ba10d11a7deb2572b3d478da59))
- **settings:** Auto-logout after inactivity (30 minutes by default) ([dec0d72](https://github.com/AlexGalhardo/doclip/commit/dec0d72f74b7f0ba10d11a7deb2572b3d478da59))
- **auth:** First-run account setup with a password checklist and 5 backup recovery codes ([dec0d72](https://github.com/AlexGalhardo/doclip/commit/dec0d72f74b7f0ba10d11a7deb2572b3d478da59))

### Fixed

- **vault:** Keep parent folders when renaming a nested vault and refuse duplicate names ([e7a9bdd](https://github.com/AlexGalhardo/doclip/commit/e7a9bdd3d723af9423ba0a11bcadb46b73cc6870))

## [0.11.0] - 2026-12-18

### Changed

- **home:** Folder, Category and Format dropdowns instead of wrapping filter strips ([7da1a0e](https://github.com/AlexGalhardo/doclip/commit/7da1a0ef4a3425a71266ac149ebd6335dc24be13))

### Removed

- **home:** Redundant horizontal folder tabs strip ([59ca35b](https://github.com/AlexGalhardo/doclip/commit/59ca35bd3e702d3ff47180e1f24477774a2dde77))

### Fixed

- **mobile:** Android APK bundler script on Windows PowerShell 5.1 ([7da1a0e](https://github.com/AlexGalhardo/doclip/commit/7da1a0ef4a3425a71266ac149ebd6335dc24be13))

## [0.10.0] - 2026-12-18

### Added

- **edit:** Interactive trim range with draggable handles, playhead and looped preview ([81f2545](https://github.com/AlexGalhardo/doclip/commit/81f254573537150dfbb1476e33c7cef2917e3f4c))
- **edit:** Move an existing crop box anywhere over the video ([81f2545](https://github.com/AlexGalhardo/doclip/commit/81f254573537150dfbb1476e33c7cef2917e3f4c))
- **history:** Copy Link, Play and View in Folder actions ([5622e22](https://github.com/AlexGalhardo/doclip/commit/5622e22315d64b38b7539c7c31405a0820727887))
- **mobile:** Built-in `yt-dlp` engine inside the Android APK ([5622e22](https://github.com/AlexGalhardo/doclip/commit/5622e22315d64b38b7539c7c31405a0820727887))

### Changed

- **download:** File name, format, folder and category right below the link, preview last ([5622e22](https://github.com/AlexGalhardo/doclip/commit/5622e22315d64b38b7539c7c31405a0820727887))
- **mcp:** Larger typography on the MCP screen ([5622e22](https://github.com/AlexGalhardo/doclip/commit/5622e22315d64b38b7539c7c31405a0820727887))

## [0.9.0] - 2026-12-17

### Added

- **ui:** Show the build version on the Login screen and in the sidebar ([bd05ec5](https://github.com/AlexGalhardo/doclip/commit/bd05ec5c9310cfcc036aa868a89e8f1028c9e992))

### Changed

- **theme:** Softer Light theme on desktop, web and mobile ([bd05ec5](https://github.com/AlexGalhardo/doclip/commit/bd05ec5c9310cfcc036aa868a89e8f1028c9e992))
- **deps:** Upgrade `laravel-rust` from 0.3.0 to 0.4.0 ([59256f4](https://github.com/AlexGalhardo/doclip/commit/59256f434da0b755ba2d931314db7c976b4484d4))

### Removed

- **login:** Password placeholder dots ([232166d](https://github.com/AlexGalhardo/doclip/commit/232166dfc50d87fffe886439a3da2e625608502d))

### Fixed

- **preview:** Stop video and audio and reset the preview when switching screens ([bd05ec5](https://github.com/AlexGalhardo/doclip/commit/bd05ec5c9310cfcc036aa868a89e8f1028c9e992))
- **mobile:** Galaxy S20 FE safe-area insets and a cleaner Login logo ([232166d](https://github.com/AlexGalhardo/doclip/commit/232166dfc50d87fffe886439a3da2e625608502d))
- **mobile:** Compile `DoClipActivity` with the Windows `javac` encoding ([7ee15d5](https://github.com/AlexGalhardo/doclip/commit/7ee15d56ff5cb2323abde10f69b150f10b8213cd))

## [0.8.0] - 2026-12-16

### Added

- **desktop:** `F11` toggles fullscreen, with the shortcut shown in Settings ([6067d99](https://github.com/AlexGalhardo/doclip/commit/6067d99c58073f27ddf9de0ba5c6992d35f71cb1))

### Changed

- **mobile:** Monochrome redesign of every screen with bottom navigation and drawer ([c01220b](https://github.com/AlexGalhardo/doclip/commit/c01220b5dc86c7199e308776d58b045774d2c159))
- **site:** Narrower landing page with direct installer links ([4f447c8](https://github.com/AlexGalhardo/doclip/commit/4f447c86b156898aa174cdb7d811b3a26c6f49d0))
- **site:** New hero headline and subtitle ([34ceea9](https://github.com/AlexGalhardo/doclip/commit/34ceea94aad5b87ff4be16485dee57bb58eb849d))
- **site:** Stack the second workflow screenshot, wrap the MCP terminal and drop technical jargon ([1aae48d](https://github.com/AlexGalhardo/doclip/commit/1aae48d1c6fe72f966d95e6eca720b083700e1ed))

### Fixed

- **mobile:** Keep headers, toasts and controls clear of the camera cutout and navigation bar ([c01220b](https://github.com/AlexGalhardo/doclip/commit/c01220b5dc86c7199e308776d58b045774d2c159))

## [0.7.0] - 2026-12-16

### Added

- **packaging:** Native installers for Windows (Inno Setup), Debian (`.deb`) and macOS (`.dmg`) ([f591e53](https://github.com/AlexGalhardo/doclip/commit/f591e53c71c2042fe10c4974e75ca54ec36ca66d))
- **packaging:** Universal Linux AppImage ([672388c](https://github.com/AlexGalhardo/doclip/commit/672388c5e29b2a68e9603fc7f28621b7f9fd64fe))
- **site:** Landing page with Astro and Tailwind CSS, published on GitHub Pages ([8267621](https://github.com/AlexGalhardo/doclip/commit/82676214e26784ffdd6f3e4b7f843f19d7e0f7d5))
- **site:** Light/dark toggle, navbar icons, official logo and scroll animations ([354e84b](https://github.com/AlexGalhardo/doclip/commit/354e84b63528c7f24fdc190b3589b3d3b9c25ed0))
- **site:** Zoom and fullscreen view for the screenshots ([1af0c2f](https://github.com/AlexGalhardo/doclip/commit/1af0c2f9bf869223a0f5152c71455163c991d03a))
- **site:** Four download buttons, one per system, in the hero ([ff67732](https://github.com/AlexGalhardo/doclip/commit/ff67732e6be8f8ca540e11635e3f5838fc00d596))

### Changed

- **ui:** Split layout for Download, Edit Video and 60 Seconds on desktop and web ([d08f78d](https://github.com/AlexGalhardo/doclip/commit/d08f78df6aaf8ec6a5b6e3fa63bb47009b642609))

### Fixed

- **ci:** Run every GitHub Actions step on Node.js 24 ([b732d1f](https://github.com/AlexGalhardo/doclip/commit/b732d1f3796b72b4c128115e391d1322c3ea433a))

## [0.6.0] - 2026-12-16

### Added

- **player:** Live MP4 audio and YouTube-style overlay controls ([4b7a79b](https://github.com/AlexGalhardo/doclip/commit/4b7a79b599be79fe877927c75a33935e6a25d58d))
- **home:** Split inspector layout on desktop and web ([95c9890](https://github.com/AlexGalhardo/doclip/commit/95c98906ab2d793e644cf481bd4a0fabff6a787d))
- **release:** Windows, Linux and macOS builds published by GitHub Actions ([4c6dede](https://github.com/AlexGalhardo/doclip/commit/4c6dede6dc99f92650d498eea4a3ae64f8a4abe4))

### Changed

- **brand:** Rename the project from MemeVault to DoClip ([04f1196](https://github.com/AlexGalhardo/doclip/commit/04f119623c05be44475a8d6221e7268495189ffe))
- **theme:** Pure black and white theme on desktop, web and mobile ([b6c0d1e](https://github.com/AlexGalhardo/doclip/commit/b6c0d1ea1ea53ed1d5d70671e72ac45f7165bc0f))

### Removed

- **player:** Button rows below the video, replaced by the overlay controls ([4b7a79b](https://github.com/AlexGalhardo/doclip/commit/4b7a79b599be79fe877927c75a33935e6a25d58d))

### Fixed

- **ci:** Unused-variable warnings on Linux and macOS ([6092eee](https://github.com/AlexGalhardo/doclip/commit/6092eeeb75fd0c9131a69419dd57721c26554b08))
- **tests:** Pick an available FFmpeg video encoder on each system ([1b03cc8](https://github.com/AlexGalhardo/doclip/commit/1b03cc859e85431baf51f3b9bfcd41a4ba084a86))

## [0.5.0] - 2026-12-15

### Added

- **player:** Inline MP3 player on desktop and web ([a421ab3](https://github.com/AlexGalhardo/doclip/commit/a421ab37dd12e443c3198ca8badcbac7ea6aa39a))
- **vault:** Level-2 subfolders inside `exports/` ([a421ab3](https://github.com/AlexGalhardo/doclip/commit/a421ab37dd12e443c3198ca8badcbac7ea6aa39a))
- **history:** Activity History tab on every target ([a421ab3](https://github.com/AlexGalhardo/doclip/commit/a421ab37dd12e443c3198ca8badcbac7ea6aa39a))
- **mcp:** Built-in MCP server (stdio and local HTTP) with 11 tools and 2 live resources ([a421ab3](https://github.com/AlexGalhardo/doclip/commit/a421ab37dd12e443c3198ca8badcbac7ea6aa39a))

### Changed

- **home:** Search by name with Folder, Category and Format dropdowns, and processing spinners ([a421ab3](https://github.com/AlexGalhardo/doclip/commit/a421ab37dd12e443c3198ca8badcbac7ea6aa39a))

### Fixed

- **desktop:** Crashes on Upload and `cookies.txt` selection ([a421ab3](https://github.com/AlexGalhardo/doclip/commit/a421ab37dd12e443c3198ca8badcbac7ea6aa39a))
- **media:** Use browser cookies only for Reddit, so locked profiles no longer break other downloads ([a421ab3](https://github.com/AlexGalhardo/doclip/commit/a421ab37dd12e443c3198ca8badcbac7ea6aa39a))

## [0.4.0] - 2026-12-15

### Added

- **home:** Three-column home, 12 vault folders with linked categories and a collapsible sidebar ([7f4e0c1](https://github.com/AlexGalhardo/doclip/commit/7f4e0c1dbe4a1f58034efc92110b0c6b518a079c))
- **download:** Reddit cookies authentication ([7f4e0c1](https://github.com/AlexGalhardo/doclip/commit/7f4e0c1dbe4a1f58034efc92110b0c6b518a079c))
- **brand:** Official project icon on every target and MIT-licensed English docs ([7f4e0c1](https://github.com/AlexGalhardo/doclip/commit/7f4e0c1dbe4a1f58034efc92110b0c6b518a079c))

### Changed

- **assets:** One global naming rule for assets (4 to 128 characters) ([7f4e0c1](https://github.com/AlexGalhardo/doclip/commit/7f4e0c1dbe4a1f58034efc92110b0c6b518a079c))

### Security

- **vault:** Hide Delete buttons while the session deletion guard is off ([7f4e0c1](https://github.com/AlexGalhardo/doclip/commit/7f4e0c1dbe4a1f58034efc92110b0c6b518a079c))

## [0.3.0] - 2026-12-15

### Added

- **ux:** Toast notifications ([f1fa048](https://github.com/AlexGalhardo/doclip/commit/f1fa048728a0a070d6c4508869ded07feadd2439))
- **vault:** `exports/` vaults with `video/` and `audio/` subfolders ([f1fa048](https://github.com/AlexGalhardo/doclip/commit/f1fa048728a0a070d6c4508869ded07feadd2439))
- **editor:** Timeline scrubber, visual crop and MP4 to MP3 extraction ([f1fa048](https://github.com/AlexGalhardo/doclip/commit/f1fa048728a0a070d6c4508869ded07feadd2439))
- **i18n:** English, Portuguese and Spanish ([f1fa048](https://github.com/AlexGalhardo/doclip/commit/f1fa048728a0a070d6c4508869ded07feadd2439))

## [0.2.0] - 2026-12-15

### Added

- **player:** 2x inline video player with zoom and fullscreen ([d6f5aff](https://github.com/AlexGalhardo/doclip/commit/d6f5affe726eb4eff16a0209189eb41fa057315a))
- **settings:** Settings screen with session delete guard, local auto-upgrade and confirmations ([d6f5aff](https://github.com/AlexGalhardo/doclip/commit/d6f5affe726eb4eff16a0209189eb41fa057315a))
- **download:** Two-stage download progress bar and tracked `uploads/` and `exports/` folders ([d6f5aff](https://github.com/AlexGalhardo/doclip/commit/d6f5affe726eb4eff16a0209189eb41fa057315a))

## [0.1.0] - 2026-12-15

### Added

- **scaffold:** Desktop, web and Android apps with login, SQLite vault, downloads from 5 platforms, FFmpeg editor and 60s splitter ([b32b0c1](https://github.com/AlexGalhardo/doclip/commit/b32b0c184dc1c31a4fc7e62b49b673862a2f3979))

### Fixed

- **scripts:** CRLF line endings in the Windows release scripts ([fa7bce7](https://github.com/AlexGalhardo/doclip/commit/fa7bce78d64c055aaa852d8a6a08fb721bf7c0b9))

[Unreleased]: https://github.com/AlexGalhardo/doclip/compare/v0.20.5...HEAD
[0.20.5]: https://github.com/AlexGalhardo/doclip/compare/v0.20.4...v0.20.5
[0.20.4]: https://github.com/AlexGalhardo/doclip/compare/v0.20.3...v0.20.4
[0.20.3]: https://github.com/AlexGalhardo/doclip/compare/v0.20.2...v0.20.3
[0.20.2]: https://github.com/AlexGalhardo/doclip/compare/v0.20.1...v0.20.2
[0.20.1]: https://github.com/AlexGalhardo/doclip/compare/v0.20.0...v0.20.1
[0.20.0]: https://github.com/AlexGalhardo/doclip/compare/v0.19.0...v0.20.0
[0.19.0]: https://github.com/AlexGalhardo/doclip/compare/v0.18.1...v0.19.0
[0.18.1]: https://github.com/AlexGalhardo/doclip/compare/v0.18.0...v0.18.1
[0.18.0]: https://github.com/AlexGalhardo/doclip/compare/v0.17.1...v0.18.0
[0.17.1]: https://github.com/AlexGalhardo/doclip/compare/v0.17.0...v0.17.1
[0.17.0]: https://github.com/AlexGalhardo/doclip/compare/v0.16.0...v0.17.0
[0.16.0]: https://github.com/AlexGalhardo/doclip/compare/v0.15.0...v0.16.0
[0.15.0]: https://github.com/AlexGalhardo/doclip/compare/v0.14.0...v0.15.0
[0.14.0]: https://github.com/AlexGalhardo/doclip/compare/v0.13.0...v0.14.0
[0.13.0]: https://github.com/AlexGalhardo/doclip/compare/v0.12.0...v0.13.0
[0.12.0]: https://github.com/AlexGalhardo/doclip/compare/v0.11.0...v0.12.0
[0.11.0]: https://github.com/AlexGalhardo/doclip/compare/v0.10.0...v0.11.0
[0.10.0]: https://github.com/AlexGalhardo/doclip/compare/v0.9.0...v0.10.0
[0.9.0]: https://github.com/AlexGalhardo/doclip/compare/v0.8.0...v0.9.0
[0.8.0]: https://github.com/AlexGalhardo/doclip/compare/v0.7.0...v0.8.0
[0.7.0]: https://github.com/AlexGalhardo/doclip/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/AlexGalhardo/doclip/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/AlexGalhardo/doclip/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/AlexGalhardo/doclip/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/AlexGalhardo/doclip/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/AlexGalhardo/doclip/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/AlexGalhardo/doclip/releases/tag/v0.1.0
