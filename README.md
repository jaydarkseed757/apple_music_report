# music-vault

A fast Rust CLI that reads your Apple Music library and generates a self-contained interactive HTML dashboard with detailed listening statistics.

## Features

### Dashboard tabs
- **Overview** — total tracks, artists, albums, plays, hours listened, and your #1 most-played track
- **Artists** — top 15 by play count, top 10 by album count
- **Tracks** — top 15 most-played with play counts and ratings
- **Genres & Eras** — genre breakdown by plays, decade chart, and tracks-added-per-year timeline
- **Five Stars** — every track you've rated 5 stars, sorted by plays
- **Playlists** — all user playlists sorted by total plays, with top track and artist per playlist
- **Other Media** — audiobooks, comedy, and spoken-word items grouped by genre with expandable track lists
- **My Bands** — dedicated page for favourite artists (Nine Inch Nails and Type O Negative) showing stat summary, 5-star tracks, and full album breakdown

### Performance
- **Binary cache** — after the first run, the parsed library is saved as a binary cache (`Library.xml.cache`) next to your XML file. Subsequent runs load from cache and complete in ~20ms instead of ~170ms. The cache is automatically invalidated and rebuilt whenever `Library.xml` is newer.
- **Release build** — `cargo build --release` enables full LLVM optimizations; parsing a 25MB library takes ~170ms vs ~1.5s in debug mode.

### Convenience
- **Auto-detection** — run with no arguments and the tool looks for `Library.xml` in the current directory, then `~/Music/Music/Music Library.xml` (Apple Music), then `~/Music/iTunes/iTunes Music Library.xml` (iTunes legacy)
- **Self-contained output** — the generated `music_dashboard.html` has no external dependencies; just open it in any browser
- **Rich run summary** — prints tracks, artists, albums, play counts, hours listened, your obsession track, 5-star count, skip-shame count, elapsed time, and peak memory usage

## Requirements

- [Rust](https://rustup.rs/) stable toolchain

## Getting Your Library.xml

1. Open the **Music** app on macOS
2. From the menu bar: **File → Library → Export Library…**
3. Save the file — pass its path to this tool, or drop it in the current directory

> The exported file is an iTunes/Apple plist XML, typically named `Library.xml`.
>
> **Export option greyed out?** Go to **Music → Settings → General** and uncheck **iCloud Music Library**, then try again.

## Build

```bash
cargo build --release
```

Binary will be at `target/release/music-vault`.

## Usage

```bash
# Auto-detect Library.xml in cwd or ~/Music
./target/release/music-vault

# Explicit path
./target/release/music-vault /path/to/Library.xml
```

Then open the output:

```bash
open music_dashboard.html
```

### Example output

```
Parsing library: ~/Music/Music/Music Library.xml
  (loaded from binary cache)
Computing stats...
  Library      ~/Music/Music/Music Library.xml
  Tracks       18089 · 1784 artists · 2402 albums
  Plays        48160 total · 3238h played · 1308h in library
  Obsession    Radio — Lana Del Rey (786 plays)
  Rated ★★★★★  92 tracks · 1367 skip-shame tracks

  Output → music_dashboard.html
  Done in 18ms · Peak RSS 23.9 MB
```

## Input format

The tool expects an Apple Music/iTunes `Library.xml` plist. Each track can include:

| Field | Type | Used for |
|---|---|---|
| `Name` | string | Track title |
| `Artist` | string | Artist aggregations |
| `Album` | string | Album count per artist |
| `Genre` | string | Genre breakdown |
| `Year` | integer | Decade chart |
| `Play Count` | integer | All play-based rankings |
| `Skip Count` | integer | Skip count tracking |
| `Rating` | integer | Five-star list (rating ≥ 100) |
| `Total Time` | integer (ms) | Hours listened |
| `Date Added` | date | Tracks-added-per-year chart |

All fields are optional — tracks with missing data are included with zero/unknown fallbacks.

## Dependencies

| Crate | Purpose |
|---|---|
| `plist` | Parse Apple plist XML |
| `serde` + `serde_json` | Deserialize tracks; serialize stats to JSON for the HTML template |
| `bincode` | Binary cache serialization |
| `clap` | CLI argument parsing |
| `anyhow` | Error handling |
| `libc` | Peak RSS memory reporting |
