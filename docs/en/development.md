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

**Watch together** needs a [server](../../server/README.md). Save its address, without `https://`, as the `CANDYPLAY_ROOMS` secret in GitHub Actions. For local builds, set the environment variable of the same name. In a build without it, each person can enter an address in **Settings → Integrations** or join with a link.

Codes entered by hand always go to that address. If you change it, codes from earlier versions stop working in the new ones.

### Signing key

Save the update signing key as `TAURI_SIGNING_PRIVATE_KEY` in a `release` environment that only accepts `v*` tags and requires your approval. Don't keep a copy in the repository secrets.

### Version and tag

Update the version in npm and Cargo, add the release notes to [CHANGELOG.md](../../CHANGELOG.md) and push a matching tag, such as `v0.3.0`. GitHub builds and publishes the installer.

Before tagging **every release**, including bug fixes, prepare the **What's new** dialog. In `src/lib/news.ts`, set `edition` to the release version and update `highlights`. Review the `news` text in `locales/es.json` and `locales/en.json`, the icons and shortcuts in `src/dialogs/News.svelte` and the previews in `src/dialogs/NewsPreview.svelte`. Check that the dialog appears once after updating and that you can reopen it from **Settings → About → See what's new**.
