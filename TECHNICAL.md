# Technical Notes

How the code is structured, why certain choices were made, and how the pieces fit together.

---

## High-level flow

```
Library.xml  →  parser.rs  →  stats.rs  →  render.rs  →  music_dashboard.html
```

1. **Parse** — the XML plist is deserialized into a `Library` struct (or loaded from a binary cache)
2. **Compute** — `Library` is walked once to produce `DashboardStats`, a plain data struct
3. **Render** — `DashboardStats` is serialized to JSON and injected into the HTML template
4. **Output** — the result is written to `music_dashboard.html`

---

## Source files

### `src/main.rs`

Entry point. Responsible for:

- **Path resolution** — checks the CLI argument first, then `./Library.xml`, then two well-known macOS locations (`~/Music/Music/Music Library.xml` for Apple Music, `~/Music/iTunes/iTunes Music Library.xml` for legacy iTunes). This lets you just drop the file in the current directory and run with no arguments.
- **Timing and memory reporting** — wraps the full run in an `Instant` and calls `getrusage(RUSAGE_SELF)` at the end for peak RSS. macOS reports RSS in bytes; Linux reports in kilobytes — both cases are handled with `#[cfg(...)]`.
- **Print summary** — everything printed to stdout after the run (track counts, obsession track, elapsed time, etc.).

### `src/parser.rs`

Parses the XML and manages the binary cache.

**Why `plist` instead of a raw XML parser?**  
Apple's Library.xml is a plist, not plain XML. The `plist` crate deserializes it directly into Rust structs via serde — no XPath or manual tag walking needed.

**Struct design — everything is `Option<T>`**  
Every track field is optional. Real libraries have tracks with missing metadata (no genre, no year, no play count). Making fields optional means a track with a missing `Play Count` gets `None`, which is treated as `0`, rather than causing a parse failure.

**Binary cache**  
Parsing a 25 MB XML file with serde takes ~170 ms. After the first run, the parsed `Library` is written to `Library.xml.cache` using `bincode` (a compact binary format). On subsequent runs, if the cache file is newer than the XML, the cache is loaded instead — dropping load time to ~20 ms.

Cache writes are best-effort: the result is discarded with `let _ = write_cache(...)`. A read-only filesystem or a permissions error won't break the tool, it just won't cache.

Cache invalidation is purely mtime-based: if `Library.xml` is newer than `Library.xml.cache`, the cache is discarded and rebuilt.

### `src/stats.rs`

Computes everything the dashboard needs from the parsed library.

**Single pass**  
All per-track work (plays, ratings, genre tallies, decade bucketing, year-added tracking, recently-added buffering) happens in one loop over `library.tracks.values()`. A second shared pass collects favourite-artist and other-media tracks together. Derived aggregations (top artists, album counts, sorted lists) are built after the loop from the maps populated during it.

**Rating scale**  
Apple stores ratings as integers: 0 = unrated, 20 = ★, 40 = ★★, 60 = ★★★, 80 = ★★★★, 100 = ★★★★★. A track is "five star" when `rating >= 100`.

**`DashboardStats` is the only output**  
Everything the template needs lives in one struct. Adding a new stat means adding a field here and populating it in `compute_stats`. Nothing else needs to change.

**Key structs**

| Struct | Used for |
|---|---|
| `TrackStat` | Individual track data — reused across top tracks, five stars, artist modals, fav bands |
| `ArtistPlayStat` | Top artists by total plays |
| `ArtistAlbumStat` | Top artists by album count |
| `GenreStat` / `DecadeStat` / `YearStat` | Chart data for the Genres & Eras tab |
| `RatingBucket` | Rating distribution chart (0–5 stars) |
| `PlaylistStat` | Playlists tab — name, play total, top track |
| `FavAlbum` / `FavArtistStats` | My Bands tab — per-album breakdown for favourite artists |
| `OtherMediaGroup` | Other Media tab — tracks grouped by genre (Audiobook, Comedy, etc.) |

**Other Media detection**  
Tracks are classified as "other media" if their `Genre` field (case-insensitive) contains `audiobook`, `comedy`, `spoken`, or `humor`. This uses the existing `Genre` field — Apple populates it reliably for these categories.

**Favourite artists**  
Artist names are matched with `eq_ignore_ascii_case` so minor capitalisation differences in the library don't cause misses.

### `src/render.rs`

Three lines of real logic:

1. Serialize `DashboardStats` to a JSON string
2. Load the template (baked in at compile time via `include_str!`)
3. Replace the `__STATS_JSON__` placeholder with the JSON string

**Why `include_str!`?**  
The compiled binary contains the entire template. No external files are needed at runtime — you can copy `music-vault` to any machine and run it. The tradeoff is that editing `template.html` requires a recompile.

---

## `template.html`

A self-contained single-file web app. No build step, no framework, no external CDN requests.

**Data injection**  
The Rust side replaces `__STATS_JSON__` with the real JSON before writing the file. Inside the template this becomes:

```js
const STATS = { ...all dashboard data... };
```

All rendering reads from this object.

**Tab system**  
Each tab is a `<div id="tab-NAME" class="tab-content">`. A single event listener on all `.tab-btn` elements toggles the `.active` class. No routing, no state management.

**Rendering**  
Each tab's content is built by a JavaScript IIFE (immediately-invoked function expression) that runs once on page load, reads from `STATS`, and writes HTML into the relevant container. Search/filter functions re-run the same render logic on a filtered slice of the data.

**Artist modal**  
Clicking an artist name anywhere in the dashboard opens a modal with that artist's top tracks. The data comes from `STATS.artist_tracks`, which is pre-computed in Rust for the top 15 artists by plays.

**Print styles**  
A `@media print` block hides the tab nav and overlays so the overview tab prints cleanly.

---

## Dependencies

| Crate | Why |
|---|---|
| `plist` | Parses Apple's plist XML format via serde — handles the format natively without manual XML parsing |
| `serde` + `serde_json` | Struct deserialization (XML → Rust) and serialization (Rust → JSON for the template) |
| `bincode` | Compact binary format for the parse cache — much faster to deserialize than plist XML |
| `clap` | CLI argument parsing and `--help` generation |
| `anyhow` | Ergonomic error handling — wraps all fallible operations without defining custom error types |
| `libc` | `getrusage` syscall for peak RSS memory reporting |
