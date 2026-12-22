# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
Each line is one change linked to its commit (see `.agents/rules/changelog.md`).

## [Unreleased]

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

[Unreleased]: https://github.com/AlexGalhardo/doclip/compare/v0.16.0...HEAD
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
