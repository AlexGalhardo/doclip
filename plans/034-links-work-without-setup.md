# 034 — Paste a link and it downloads: Reddit without cookies, and a site check that can be audited

- Priority: P1 (asked by the owner on 2026-12-27, for v0.17.0). Effort: M. Risk: MED (depends on sites).
- Lane: `C:/dev/doclip-wt/core`, after plan 031 (both change `shared/media.rs`). Surfaces: `shared/`, the Java engine of Android, texts, docs.

## What was measured (2026-12-27, no cookies, yt-dlp 2026.08.19 and 2026.12.12, same results)

| Site | Result |
| :--- | :--- |
| Instagram | 3 of 3 public posts work |
| X.com | 2 of 3 work; the third is a post of 2015 whose video host no longer exists |
| TikTok | 2 of 3 work; the third is blocked for this address by TikTok |
| Reddit | **0 of 4**: posts answer "Account authentication is required"; `v.redd.it/<id>` answers 403 on its web page |

`www.reddit.com/....json`, `api.reddit.com`, `old.reddit.com` and `/svc/shreddit` all refuse visitors now. What still answers without an account:

- `https://embed.reddit.com/r/<sub>/comments/<id>/<slug>/`, the public page for embedding a post in other sites: 200, with a browser `User-Agent` (403 without one). The HTML has
  `src="https://v.redd.it/<video>/HLSPlaylist.m3u8?..."` and `packaged-media-json="..."` (HTML-escaped JSON: `playbackMp4s.duration` and `permutations[].source.{url,dimensions}`).
- `https://v.redd.it/<video>/HLSPlaylist.m3u8` and `/DASHPlaylist.mpd`: 200. `yt-dlp` downloads both. Checked: a whole post in 5 s, 720p, no cookies.
- `https://www.reddit.com/oembed?url=<post>`: 200, JSON with `title` and `author_name`.

A post without a video of Reddit (a link to another site, a picture) has no `v.redd.it/<video>` in the page. Beware of `v.redd.it/link` in the page: it is not a video id.

## Behaviour

1. **Reddit posts**: read the embed page, take the video id, ask `oembed` for the title, and give yt-dlp the HLS address (it has the sound when there is any). Accept
   `reddit.com/r/.../comments/<id>...`, `old.`, `new.`, `redd.it/<id>`, `v.redd.it/<id>` and the short share links `reddit.com/r/<sub>/s/<code>` (follow their redirect, only to a host of Reddit).
   `source_url` keeps the link of the person.
2. A post that points to another site (YouTube, X, ...) downloads from there, with the name of that site in the message. A post without a video says so.
3. **Cookies only as the last way**, for private or restricted communities: try without them first, everywhere, and use the configured ones when the public way fails. The cookie rows leave the Download screens and
   appear only when a link was refused for that reason; they stay in Settings.
4. **Old yt-dlp**: when a site fails for a reason that is not the login, the length or a removed post, and the yt-dlp that DoClip manages is not the newest, update it once (the function exists, with its SHA-256 check) and try again. Never
   update a yt-dlp that the person installed. At most once a day.
5. Messages say what happened in plain words in the three languages: removed or private, blocked in your country, needs an account, site out of reach. No instructions about cookies unless they would help.
6. **Android** (`LocalYtDlpEngine.java`): the same steps for Reddit. Say in the report what could not be tried without an ARM phone.
7. The page is data: size limit (4 MB), time limit, only `https`, only hosts of Reddit, the id only `[a-z0-9]+`. Nothing of the page reaches a command line except that id.

How to fetch: use what `shared/` already uses to fetch pages and thumbnails; no new dependency.

## The site check

`desktop/tests/live_sites_test.rs`, `#[ignore]`, run by hand (`cargo test --test live_sites_test -- --ignored --nocapture`) and never by CI: the machines of GitHub are refused by these sites.

- `desktop/tests/live_sites.json`: at least 4 public links per site (YouTube, X.com, Reddit, Instagram, TikTok), short, from official accounts, with what is expected (site, least length). Include for Reddit: a post, a
  short link, `v.redd.it`, a post with sound, a post that links to YouTube, a post without a video.
- Each link goes through the same functions as the app: read the link, download MP4, and for one per site MP3. No cookies configured.
- It writes `logs/site-check/<date-time>.json` and `.md`: DoClip version, yt-dlp version, link, time, result, exact error, file size, SHA-256, codec, resolution and length by `ffprobe`. Anyone can repeat it and compare. `logs/` is ignored by git; the summary table of
  the run goes in `docs/testing-and-debugging.md` with its date.
- A link that disappeared is told apart from a failure of DoClip. The check passes when every site has at least 3 working links and all the Reddit forms work.

## Tests without the network

Fixtures cut from the real pages (without names of people): video id found, `v.redd.it/link` ignored, a post without a video, a crosspost, escaped JSON, page too large, a redirect to another host refused, every accepted form of
address, cookies tried last, yt-dlp updated at most once.

## STOP and report

- The embed page stops answering, or asks for an account.
- Something would need the password or the cookies of a person, or a way around a login or an age check. DoClip only reads what Reddit shows to visitors.

## Done when

The site check passes with its report; fmt, clippy with `-D warnings` and the tests pass in the three apps; `README.md`, `docs/` and `site/` no longer ask for cookies as a step for Reddit.
