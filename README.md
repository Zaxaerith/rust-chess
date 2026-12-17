# RUST CHESS

<p align="center"><img src="docs/media/banner.svg" alt="RUST CHESS" width="100%"></p>

<p align="center"><img src="assets/app-icon.png" alt="Rust Chess application icon" width="48"> <strong>Native Rust desktop chess for playing, studying and analysis.</strong></p>

<p align="center">
  <a href="https://github.com/Zaxaerith/rust-chess/releases/latest"><img alt="Published release" src="https://img.shields.io/github/v/release/Zaxaerith/rust-chess?style=flat-square"></a>
  <a href="https://github.com/Zaxaerith/rust-chess/actions/workflows/build.yml"><img alt="CI" src="https://github.com/Zaxaerith/rust-chess/actions/workflows/build.yml/badge.svg?branch=main"></a>
  <a href="LICENSE"><img alt="Code license: GPL-3.0-or-later" src="https://img.shields.io/badge/code%20license-GPL--3.0--or--later-506779?style=flat-square"></a>
  <img alt="Rust" src="https://img.shields.io/badge/language-Rust-b7410e?style=flat-square&amp;logo=rust">
  <img alt="Target platform" src="https://img.shields.io/badge/platform-Windows%2011%20x64-0078D4?style=flat-square">
  <img alt="GPUI" src="https://img.shields.io/badge/frontend-GPUI-60766b?style=flat-square">
</p>
<p align="center"><a href="https://github.com/Zaxaerith/rust-chess/releases/latest"><strong>Download published build</strong></a> · <a href="https://github.com/Zaxaerith/rust-chess/releases">Releases</a> · <a href="https://github.com/Zaxaerith/rust-chess/issues">Report an issue</a></p>
<p align="center">GPUI · PGN/FEN · UCI analysis · Position editor · Puzzle training</p>

GitHub lists v0.3.0 as a published release; the historical RC delivery notes below are retained. See Releases for distributed builds.

---

[简体中文](README_ZH.md)

Rust Chess is a native Rust desktop chess application. **v0.3.0 is an unreleased Release Candidate**: GPUI is now the only application frontend. M0–M4 UI migration is complete and M4-A/B/C have passed user acceptance; the final RC still needs the user's startup, compatibility and lifecycle check. [M5 delivery record](docs/GPUI_M5_v0.3.0.md).

## Build and run

Target: Windows 11 x64, Rust stable MSVC and Windows SDK. GPUI Kit is locked to **0.8.1**, with **gpui-pre 0.3.10**; do not add another GPUI version. Use a Visual Studio Developer PowerShell with SDK `rc.exe`/`fxc.exe` available. Select `RC` for the SDK compiler, or use the existing `windres`/`WINDRES` resource compiler path.

```powershell
$env:RC = (Get-Command rc.exe -ErrorAction Stop).Source
cargo build --release --locked --bin chess_rust -j 2
# Start manually using existing settings and data
.\target\release\chess_rust.exe
# Optional isolated mode: defaults and temporary module data
.\target\release\chess_rust.exe --poc
```

`cargo run --locked -j 2` launches the same GPUI application. There is no frontend feature to enable and no `chess_gpui` build target. `chess_rust.exe` remains the local filename; the authorized Windows release ZIP uses **rust-chess.exe**. Historical executables in the repository/target are not current build outputs. Piece PNGs, brand artwork, ECO data and puzzles are embedded; no external chess engine is bundled.

## Workspaces

- **Game**: two players or Pleco (either color, five levels), legal click/drag moves, four promotion choices, castling, en passant, animation, undo, premoves, move confirmation, hints, clocks and game results. Game tools include PGN/FEN, Replay and UCI analysis.
- **Position Editor / Study**: twelve piece tools and eraser, unrestricted Setup drafts, flip, 128 snapshots and redo, all six FEN fields with validation. Only a strictly valid draft enters an independent legal study line, up to 4096 plies. Navigation and replacing a continuation affect only the study. Explicit workspace save, FEN/PGN export and unsaved guards preserve the original schema.
- **Advanced Replay / PGN Library**: stable-node nested RAV tree, comments/NAGs, Unicode editing, navigation, playback at 0.5×–4×, annotated PGN round trips, search/filter/sort/favorite, collection import/cancel, saved-library edits and guarded removal. Replay never changes the live game.
- **UCI / Game Review**: explicitly select and enable your local engine; bounded time/Threads/Hash, MultiPV 1–3, SAN PV, white-view score/Mate/Bound, arrows and advantage bar. One persistent controller is shared; batch Review and manual analysis are exclusive. Review analyzes original mainline P0…PN with progress/pause/resume/cancel, cached evidence, move classification and curve navigation. Default 500 ms/position, GPUI maximum 160 plies. Advantage is not a win probability; incomplete evidence remains Unrated. Single-point analysis stays disabled on non-mainline RAV branches.
- **Opening Explorer**: original pinned Lichess CC0 ECO routes, actual-path/position/transposition recognition, search, continuations, associated Library games, cancellable cached local statistics. Only local completed-game samples contribute W/D/L ratios; reference entries are not game samples. Statistics retain the original first 40 plies / first visit per game rule.
- **Offline Puzzles**: 512 pinned Lichess CC0 puzzles, 12 themes and difficulty/mode filters, original initial opponent move/responses, hints/reveal/retry/skip, read-only answer replay, CSV packs, cancellation and saved progress.
- **Personal Repertoire**: white/black libraries, shared prefixes/branches/multiple answers, route editing and ECO, additions from Opening/Library, JSON backup/import/merge, guarded saves. Original due/new/free/error modes, hints/reveal/retry, recent recall and UTC Leitner 1–5 scheduling at 1/3/7/14/30 days. Maximum 24 books / 1000 total routes / 80 plies per route.
- **Settings**: 10 themes, 6 board palettes, 5 piece sets, 11 languages; all original mode, display, board, input and clock preferences. Native inputs support Unicode, selection, clipboard and IME. 1280×720 uses a board-first workspace; narrow windows can switch to context panels and scroll.

The inherited resignation/draw-confirmation preference is preserved as a stored setting; the original business layer has no resignation/draw-offer command. The GUI migration does not invent one.

## Existing data and configuration

No automatic migration, cleanup or schema change is performed. `settings.cfg` stays **beside the executable**, with the same keys and defaults. Keep a new EXE in the same directory to retain that configuration. Renaming `chess_rust.exe` to the release basename does not change the settings filename. Moving to a different directory uses that directory's settings.

Other data remain in `%LOCALAPPDATA%\RUST CHESS`, respecting `RUST_CHESS_DATA_DIR`:

| Data | Existing format |
| --- | --- |
| Current game | autosave-v1.json, SHA-256 envelope and clock history |
| Editor/study | position-workspace-v1.json, explicit save, restore in Edit |
| Library | library-v1 index and managed annotated PGNs |
| Puzzle | puzzles-v1/user.json and puzzle-progress-v1.json |
| Repertoire | repertoires-v1.json and repertoire-progress-v1.json, separate content/progress |
| Analysis/review/openings | analysis.cfg, review-cache-v1 and opening-stats-v1 |

`RUST_CHESS_DATA_DIR` does **not** relocate settings.cfg. Save failures preserve pending changes; damaged/unknown files remain intact. Save/discard/cancel guards apply before leaving or closing. Clocks pause outside the real Game; study, replay and training never commit their moves to it. External engines require explicit user enablement each session. PGN/FEN parsing, limits and identities use the original shared Rust modules.

## Validation and release

```powershell
cargo fmt --all --check
cargo clippy --locked --all-targets -j 2 -- -D warnings
cargo test --release --locked -j 2 -- --test-threads=2
cargo build --release --locked --bin chess_rust -j 2
.\package.ps1 -SkipBuild -VerifyOnly
```

Local validation generates no formal ZIP or extracted release tree. `VerifyOnly` checks pinned data, dependency license evidence, input inventory and the final EXE's Common Controls v6 manifest, PerMonitorV2 DPI and icons. Unknown/unresolved evidence blocks packaging; there is no QA license bypass.

The release workflow builds `target/release/chess_rust.exe`, packages it as `rust-chess.exe` plus required notices/checksums, and verifies the ZIP. After RC user acceptance and separate authorization, Luna handles GitHub Actions and the formal release. This candidate does not authorize pushing, tagging or triggering that workflow. See [RELEASE.md](RELEASE.md).

The only production GUI is GPUI. Historical pixel renderers/Win32 close-adapter checks live under `src/test_support`, compile only for tests and cannot launch a second frontend. `ab_glyph` and the direct PNG decoder are dev dependencies for those preserved checks; minifb is absent from Cargo.lock. Automated Rust/Mock/static evidence and human GUI acceptance are recorded separately.

## Architecture and licensing

`main.rs` launches GPUI; `app.rs`, `native_adapter.rs` and `ui_model.rs` retain shared commands/state. `src/gpui/` separates shell, board, workspaces and components. shakmaty owns rules, Pleco owns local play, and the existing PGN/FEN, UCI, persistence and training modules retain their behavior.

Application: **GPL-3.0-or-later** ([LICENSE](LICENSE)). [Third-party notices](THIRD_PARTY_NOTICES.md), [asset attribution](assets/ATTRIBUTION.md), [locked dependency inventory](LICENSES/dependencies/INDEX.md). SeaHash's exact-version Debian copyright/full-MIT evidence is explicitly distinguished from upstream source files and the standard MIT reference; see [license review](LICENSES/upstream/GPUI_LICENSE_REVIEW.md).

Earlier delivery reports ([M0–M2](GPUI_M0_M2_v0.3.0.md), [M3](GPUI_M3_v0.3.0.md), [M4](GPUI_M4_v0.3.0.md)) describe their historical binaries and checks. Their dual-frontend build instructions are superseded by this README.
