# Build, test and translate Candyplay

[Back to the README](../../README.md) &emsp; [Español](../es/development.md)

## Build

You'll need Node.js with npm and the [Tauri tools for Windows](https://v2.tauri.app/start/prerequisites/). Run these commands in PowerShell from the project folder.

```powershell
npm.cmd ci
npm.cmd run release
```

You'll find the app in `build\Candyplay` and the installer in `build`.

The build downloads the [mpv](https://mpv.io/) listed in `scripts/mpv.json`, which GitHub compiles with [this script](../../scripts/mpv/build.sh). If that file is missing or you change `scripts/mpv`, mpv is compiled on your computer and uses about 3 GB in `.tools`. Avoid spaces and accented characters in the project path. If compilation fails locally, the build falls back to a version of mpv without Lossless Scaling support.

Run `npm.cmd run desktop` to open Candyplay in development mode.

## Test

```powershell
npm.cmd run check
npm.cmd test
cargo test --release --manifest-path src-tauri/Cargo.toml
```

### Local room server

You'll need Node.js 24 or later.

```powershell
npm.cmd --prefix server ci
npm.cmd --prefix server run check
npm.cmd --prefix server test
npm.cmd --prefix server start
```

## Change the database

Raise `SCHEMA` in `src-tauri/src/catalog/store.rs` only if an earlier version could damage or misread the library, because it will stop opening it. Adding a table or an optional column doesn't require it.

## Translate

Translate a copy of [`locales/en.json`](../../locales/en.json) and save it under the language code, such as `locales/fr.json`. Run `npm.cmd test` to check for missing translations.

## Publish a release

### Sign-in clients

To enable sign-in, register each client once and save its public client ID as a GitHub Actions secret. MyAnimeList rankings also use `CANDYPLAY_MAL_CLIENT_ID`.

| Client | Redirect URL | GitHub Actions secret |
| --- | --- | --- |
| MyAnimeList (app type `other`) | `http://127.0.0.1:52841/callback` | `CANDYPLAY_MAL_CLIENT_ID` |
| [AniList](https://anilist.co/settings/developer) | `http://127.0.0.1:52842/callback` | `CANDYPLAY_ANILIST_CLIENT_ID` |

For local builds, set the same environment variables or add them to the `[env]` section of `.cargo/config.toml`. Never include a Client Secret or personal tokens in a build.

### Room server

**Watch together** needs a [server](../../server/README.md). To include a default one, save its address, without `https://`, as the `CANDYPLAY_ROOMS` secret in GitHub Actions. For local builds, set the environment variable of the same name.

### Signing key

Save the update signing key as `TAURI_SIGNING_PRIVATE_KEY` in a `release` environment that only accepts `v*` tags and requires your approval. Don't keep a copy in the repository secrets.

### Version and tag

Update the version in npm and Cargo, add the release notes to [CHANGELOG.md](../../CHANGELOG.md) and push a matching tag, such as `v0.3.0`. GitHub builds and publishes the installer.

Before tagging **every release**, including bug fixes, prepare the **What's new** dialog:

- In `src/lib/news.ts`, add an entry with `version` and `highlights` at the start of `releases`. Use new keys and keep the earlier ones for people who skip versions.
- Write the `news` text in `locales/es.json` and `locales/en.json`.
- Review the icons and shortcuts in `src/dialogs/News.svelte` and the previews in `src/dialogs/NewsPreview.svelte`.
- In `CHANGELOG.md`, follow the [1.0.2 example](../../CHANGELOG.md#102--2026-12-30). Start each language block (`### English` and `### Español`) with a one-sentence summary. Use level-four headings for categories with changes (`#### ✨ New features`, `#### 🎨 Improvements`, `#### 🐛 Fixes` and `#### 🔒 Privacy and compatibility`). Keep categories and bullets in sync across both languages.
- Write each bullet on one line. Explain what changed, where to find it and any action users need to take. Put the installer after the list in each language and the comparison link at the end of the release. GitHub publishes the entry and **All release notes** shows the summary and grouped lists.

Test upgrades from the previous release and from an older one. The dialog should appear once and show only the versions since the last update. **Settings → About → See what's new** should show all highlights.
