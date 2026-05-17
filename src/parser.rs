use std::collections::HashMap;
use std::path::Path;

use anyhow::Context;
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, Debug, Default, Clone)]
pub struct Library {
    #[serde(rename = "Tracks", default)]
    pub tracks: HashMap<String, Track>,
    #[serde(rename = "Playlists", default)]
    pub playlists: Vec<Playlist>,
}

#[derive(Deserialize, Serialize, Debug, Default, Clone)]
pub struct Track {
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "Artist")]
    pub artist: Option<String>,
    #[serde(rename = "Album")]
    pub album: Option<String>,
    #[serde(rename = "Genre")]
    pub genre: Option<String>,
    #[serde(rename = "Year")]
    pub year: Option<i64>,
    #[serde(rename = "Play Count")]
    pub play_count: Option<i64>,
    #[serde(rename = "Skip Count")]
    pub skip_count: Option<i64>,
    #[serde(rename = "Total Time")]
    pub total_time: Option<i64>,
    #[serde(rename = "Rating")]
    pub rating: Option<i64>,
    #[serde(rename = "Date Added")]
    pub date_added: Option<plist::Date>,
}

#[derive(Deserialize, Serialize, Debug, Default, Clone)]
pub struct Playlist {
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "Playlist ID")]
    pub playlist_id: Option<i64>,
    /// true = the "Library" master playlist
    #[serde(rename = "Master")]
    pub master: Option<bool>,
    /// Present on system playlists (Downloaded, Music, etc.)
    #[serde(rename = "Distinguished Kind")]
    pub distinguished_kind: Option<i64>,
    /// true = folder container, not a real playlist
    #[serde(rename = "Folder")]
    pub folder: Option<bool>,
    #[serde(rename = "Playlist Items", default)]
    pub items: Vec<PlaylistItem>,
}

#[derive(Deserialize, Serialize, Debug, Default, Clone)]
pub struct PlaylistItem {
    #[serde(rename = "Track ID")]
    pub track_id: Option<i64>,
}

/// Load library from binary cache if it's newer than the XML, otherwise parse XML and write cache.
pub fn parse_library(path: &Path) -> anyhow::Result<(Library, bool)> {
    let cache_path = path.with_extension("xml.cache");

    if let Ok((xml_mtime, cache_mtime)) = mtime(path).and_then(|x| Ok((x, mtime(&cache_path)?))) {
        if cache_mtime >= xml_mtime {
            if let Ok(library) = load_cache(&cache_path) {
                return Ok((library, true));
            }
        }
    }

    let library: Library = plist::from_file(path)
        .with_context(|| format!("Failed to parse library file: {}", path.display()))?;

    // Best-effort cache write — ignore errors so a read-only filesystem doesn't break the tool
    let _ = write_cache(&cache_path, &library);

    Ok((library, false))
}

fn mtime(path: &Path) -> anyhow::Result<std::time::SystemTime> {
    Ok(std::fs::metadata(path)?.modified()?)
}

fn load_cache(path: &Path) -> anyhow::Result<Library> {
    let bytes = std::fs::read(path)?;
    bincode::deserialize(&bytes).map_err(|e| anyhow::anyhow!("Cache decode error: {e}"))
}

fn write_cache(path: &Path, library: &Library) -> anyhow::Result<()> {
    let bytes = bincode::serialize(library)?;
    std::fs::write(path, bytes)?;
    Ok(())
}
