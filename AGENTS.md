# AGENTS.md

## Project Overview

Claket is a native desktop soundboard built with **Tauri v2** (Rust backend) and **Vue 3 + TypeScript** (frontend). It plays sounds with low latency on a selectable output device (hardware or virtual audio cable such as VoiceMeeter / VB-Audio), mirrors imported sounds into the app data directory, and provides a multi-page button grid, global shortcuts and live level meters.

## Repository Structure

- `src/` – Vue 3 frontend (`<script setup lang="ts">`), Pinia store (`src/stores/audio.ts`), composables (`src/composables/`), app components and shadcn-vue primitives (`src/components/ui/`).
- `src/style.css` – Tailwind CSS v4 CSS-first configuration and theme tokens (no `tailwind.config.js`).
- `src-tauri/` – Rust backend crate `claket` (library `claket_tauri_lib`, binary entry in `src/main.rs`).
- `src-tauri/src/lib.rs` – Tauri builder, plugins, global shortcut commands, drag-and-drop listener.
- `src-tauri/src/audio.rs` – Audio engine: cpal device enumeration, rodio outputs/sinks, Symphonia decoding + custom Opus/Ogg decoder (`opus` / `ogg` crates), metering, sound file storage.
- `src-tauri/src/error.rs` – `AppError` (thiserror) shared backend error type.
- `src-tauri/capabilities/default.json` – Tauri v2 permissions.
- `src-tauri/tauri.conf.json` – App config (`com.sk4ur.claket`, Vite dev server on port 1420, CSP `null`).
- `.cargo/config.toml` – Cargo env config setting `CMAKE_POLICY_VERSION_MINIMUM=3.5` for the vendored Opus build.
- `.github/workflows/release.yml` – Release build workflow (tag `v*` or manual dispatch).

## Commands

Run frontend commands from the repo root and Rust commands from `src-tauri/`.

```bash
bun install                                   # install frontend deps (bun only)
bun run dev                                   # Vite dev server only (http://localhost:1420)
bun run tauri dev                             # full desktop app (Tauri runs beforeDevCommand)
bun run build                                 # frontend typecheck + bundle (vue-tsc --noEmit && vite build)
bun run tauri build                           # production installer

cd src-tauri
cargo fmt --all -- --check                    # formatting check (nightly rustfmt)
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo test                                    # no tests configured yet
```

Notes:

- The Rust toolchain is **nightly** (CI uses `dtolnay/rust-toolchain@nightly`); `src-tauri/rustfmt.toml` enables unstable import grouping options.
- `.cargo/config.toml` sets `CMAKE_POLICY_VERSION_MINIMUM=3.5` so `audiopus_sys` builds with recent CMake versions; keep this file in place.
- `bun run dev` does **not** launch the Tauri window; use `bun run tauri dev` for the desktop app.

## Architecture

- **Frontend state**: Pinia store `useAudioStore` (`src/stores/audio.ts`) owns pages, buttons, selected device, volumes and active playback UI. Persistence uses `@tauri-apps/plugin-store` (`store.bin`). It calls the backend with `invoke` and subscribes to events with `listen`.
- **Backend state**: `AudioState` (managed Tauri state in `audio.rs`) holds the current device name, master volume, instance counter, duration cache, one `OutputStream` per device in `active_streams` (wrapped in `SendOutputStream` and guarded by a `Mutex`), a `sinks` map of `PlaybackInstance`, and `MeterManager` (background thread emitting `master-level`).
- **Playback**: `play_sound` spawns a thread per instance that tracks pause/seek position, emits `audio-progress` every 30 ms and `audio-finished` when the sink drains. Pausing, seeking, stopping, per-button volume and device migration are handled by the other audio commands.
- **Decoding**: `is_opus_ogg` detects Ogg Opus files and uses the custom `OpusOggSource`; all other formats go through `SymphoniaSource`. Seeking and device migration currently recreate sources with `SymphoniaSource` only.
- **File storage**: `save_sound_file` copies imported files into `app_data_dir/sounds/` (adding a Unix-timestamp suffix on name collisions); `delete_sound_file` removes them. The frontend stores these copied paths, not the original files.
- **Tauri commands**: `list_audio_devices`, `set_audio_device`, `update_master_volume`, `play_sound`, `preload_sound`, `toggle_pause_instance`, `stop_instance`, `seek_instance`, `stop_all`, `update_button_volume`, `save_sound_file`, `delete_sound_file`, `register_global_shortcut`, `unregister_global_shortcut`.
- **Backend events emitted to frontend**: `audio-progress`, `audio-finished`, `master-level`, `file-dropped` (from the Rust `tauri://drag-drop` listener), `global-shortcut-triggered`.
- **Plugins**: `dialog`, `opener`, `store`, `global-shortcut`.

## Code Style & Conventions

### Frontend

- Vue 3 Composition API with `<script setup lang="ts">`; keep components and composables small and modular.
- Styling uses Tailwind CSS v4 utilities and shadcn-vue / Reka UI components (`src/components/ui/`).
- Typecheck before finishing: `bun run build` (runs `vue-tsc --noEmit`) or `bunx vue-tsc --noEmit`.
- No i18n library is installed yet; user-facing strings are currently plain English.
- Tauri converts command argument names between camelCase in JS and snake_case in Rust (e.g. `deviceName` → `device_name`).

### Rust backend

- **Errors**: use `AppError` (`src-tauri/src/error.rs`, `thiserror`). Internal helpers return `Result<T, AppError>` and propagate with `?`; Tauri commands keep `Result<T, String>` and convert via `From<AppError> for String`. Do not introduce `Result<T, String>` in internal helpers.
- **No panics in runtime paths**: never `.unwrap()` / `.expect()` on mutex locks or fallible I/O in production code; map lock poisoning to `AppError::LockPoisoned("resource name")`. `.expect` is only acceptable for fatal startup failure in `lib.rs`.
- **Lints**: `clippy::all` and `redundant_clone` are denied in `Cargo.toml`. Fix warnings instead of silencing them; when a lint must be ignored, use `#[expect(lint, reason = "...")]` (never `#[allow]`) with a justification comment.
- **Formatting**: `src-tauri/rustfmt.toml` groups imports std / external crates / crate. Run `cargo fmt --all`.
- **Docs & comments**: `//!` module docs and `///` doc comments on public items and non-trivial functions (including `# Errors` when relevant). `//` comments only explain non-obvious "why". Every `unsafe` block/impl needs a `// SAFETY:` comment explaining the invariant.
- **Idioms**: prefer borrowing (`&Path`, `&str`, `&[T]`) over cloning; use `let ... else` for early returns; use named structs instead of long tuples; scope mutex guards as tightly as possible and avoid nested locks when practical.
- **Audio logic** belongs in Rust (`src-tauri/src/audio.rs`), never in the frontend/Web Audio API.

## Testing & Verification

- Frontend: `bun run build` (must pass before considering a task done).
- Backend: from `src-tauri/`, run `cargo fmt --all -- --check` and `cargo clippy --all-targets --all-features --locked -- -D warnings`.
- No unit/integration test suites are configured. Backend tests are written only when explicitly requested.
- Audio changes require manual verification with `bun run tauri dev` (play a sound, switch output device, pause/seek, volume, global shortcut).

## Guardrails

- Do not modify `src-tauri/icons/` unless specifically requested.
- Never move audio processing out of the Rust backend.
- Use `bun` for JavaScript dependencies (never npm/yarn/pnpm) and `cargo`/`rustup` for Rust.
- Do not weaken Tauri capabilities (`src-tauri/capabilities/default.json`) or change command/event names without updating both sides.
- CSP is currently `null` in `tauri.conf.json` (known tech debt; tighten only when asked/planned).
- Never read, print or commit secrets; the release workflow only uses the built-in `secrets.GITHUB_TOKEN`.
- Deployment is manual via the GitHub Actions release workflow (macOS universal, Ubuntu 22.04, Windows; requires `libopus-dev` on Ubuntu and `brew install opus pkg-config` on macOS).
