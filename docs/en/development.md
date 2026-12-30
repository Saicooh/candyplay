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

### Local rooms

With Node.js 24 or later, run `npm.cmd --prefix server ci`, `npm.cmd --prefix server run check` and `npm.cmd --prefix server test`. To test two players, start the server with `npm.cmd --prefix server start`. In a second PowerShell window, with bundled mpv available and a local video at least 30 seconds long, run

```powershell
$env:CANDYPLAY_TEST_PORT = '8787'
$env:CANDYPLAY_TEST_VIDEO = (Resolve-Path '.\test.mkv').Path
cargo test --manifest-path src-tauri/Cargo.toml -- --ignored two_players_share_chat
```

The test creates a local room, joins by invitation, plays two copies, seeks from the second player, sends a chat message and checks that both players pause together. It leaves your library untouched.

## Change the database

Raise `SCHEMA` in `src-tauri/src/catalog/store.rs` only if an earlier version could damage or misread the library, because it will stop opening it. Adding a table or an optional column doesn't require it.

Schema 2 separates the file (`media.id`), episode (`episode_id`) and series (`series_id`). Editions of an episode share its ID. NCOP, NCED, OVA and OAD extras remain distinct even when numbered alike. Older clients could mark all of them watched together. Keep the pre-migration SQLite copy if you need to roll back to an earlier version.

Migration runs in a transaction. When renumbering multiple editions, use `stage_numbers` and `finish_numbers` in the same transaction. Portable JSON backups match names and numbering because local IDs may differ between libraries.

Each window sends its latest revision as `since`. SQLite records changes in the same transaction as the edit. `snapshot_since` returns changed files, deleted IDs and library preferences if they changed. Readers more than 4,096 changes behind receive a full snapshot.

## Playback

`src/lib/playbackPlan.ts` selects editions and navigation targets. Rust starts mpv with a private IPC channel, saves progress and handles list updates. Lua draws controls, edits the live queue and sends events. Rust reads `status.json` on exit to recover the final state if mpv closed the channel first.

Public sessions emit `playback-state`. The `control_playback` command accepts `pause`, `seek` in seconds and `speed` from 0.5 to 2. It requires the active session token. Private sessions skip those events and progress updates.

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

**Watch together** needs a [server](../../server/README.md). To include a default server, save its address, without `https://`, as the `CANDYPLAY_ROOMS` secret in GitHub Actions. For local builds, set the environment variable of the same name. In a build without it, each person can enter an address in **Settings → Integrations** or join with a code that includes it.

**Copy code** adds `@` and the address when the room isn't on the default server. A code without an address uses the selected server. Discord invites carry a link with the address.

### Signing key

Save the update signing key as `TAURI_SIGNING_PRIVATE_KEY` in a `release` environment that only accepts `v*` tags and requires your approval. Don't keep a copy in the repository secrets.

### Version and tag

Update the version in npm and Cargo, add the release notes to [CHANGELOG.md](../../CHANGELOG.md) and push a matching tag, such as `v0.3.0`. GitHub builds and publishes the installer.

Before tagging **every release**, including bug fixes, prepare the **What's new** dialog. In `src/lib/news.ts`, prepend an entry with `version` and `highlights` to `releases`. Highlight only what matters to the people using Candyplay, with no fixed number of features. Settings, fixes and minor improvements belong only in `CHANGELOG.md`. Use new keys and keep the earlier entries for people who skip versions. Review the `news` text in `locales/es.json` and `locales/en.json`, the icons and shortcuts in `src/dialogs/News.svelte` and the previews in `src/dialogs/NewsPreview.svelte`.

Test upgrades from the previous release and from an older one. Check that the automatic dialog appears once and groups only the versions since the last update. **Settings → About → See what's new** should show all highlights. **All release notes** reads the bullet points under each release's `### English` and `### Español` headings in `CHANGELOG.md`.
