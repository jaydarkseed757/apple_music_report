use std::collections::{HashMap, HashSet};

use serde::Serialize;

use crate::parser::Library;

// ── Existing output structs ───────────────────────────────────────────────────

#[derive(Serialize, Debug)]
pub struct ArtistPlayStat {
    pub artist: String,
    pub plays: i64,
    pub track_count: usize,
}

#[derive(Serialize, Debug, Clone)]
pub struct TrackStat {
    pub name: String,
    pub artist: String,
    pub album: String,
    pub plays: i64,
    pub total_time_ms: i64,
    pub rating: i64,
}

#[derive(Serialize, Debug)]
pub struct ArtistAlbumStat {
    pub artist: String,
    pub album_count: usize,
    pub track_count: usize,
}

#[derive(Serialize, Debug)]
pub struct GenreStat {
    pub genre: String,
    pub plays: i64,
    pub track_count: usize,
}

#[derive(Serialize, Debug)]
pub struct DecadeStat {
    pub decade: i64,
    pub plays: i64,
    pub track_count: usize,
}

#[derive(Serialize, Debug)]
pub struct YearStat {
    pub year: i32,
    pub track_count: usize,
}

#[derive(Serialize, Debug)]
pub struct SkipStat {
    pub name: String,
    pub artist: String,
    pub plays: i64,
    pub skips: i64,
    pub skip_ratio: f64,
}

// ── New output structs ────────────────────────────────────────────────────────

/// Count of tracks per star rating (0 = unrated, 1–5 = rated).
#[derive(Serialize, Debug)]
pub struct RatingBucket {
    pub stars: u8,
    pub count: usize,
}

/// A track that has never been played.
#[derive(Serialize, Debug)]
pub struct NeverPlayedTrack {
    pub name: String,
    pub artist: String,
    pub album: String,
    pub year_added: Option<i32>,
}

/// One album's worth of data for a favourite artist.
#[derive(Serialize, Debug)]
pub struct FavAlbum {
    pub name: String,
    pub track_count: usize,
    pub total_plays: i64,
    pub tracks: Vec<TrackStat>,
}

/// Full stats for a favourite artist.
#[derive(Serialize, Debug)]
pub struct FavArtistStats {
    pub artist: String,
    pub total_tracks: usize,
    pub total_plays: i64,
    pub five_star_count: usize,
    pub five_star_tracks: Vec<TrackStat>,
    pub albums: Vec<FavAlbum>,
}

/// One genre group for the Other Media tab (audiobooks, comedy, etc.).
#[derive(Serialize, Debug)]
pub struct OtherMediaGroup {
    pub genre: String,
    pub track_count: usize,
    pub total_plays: i64,
    pub albums: Vec<FavAlbum>,
}

/// Aggregated stats for a single user playlist.
#[derive(Serialize, Debug)]
pub struct PlaylistStat {
    pub name: String,
    pub track_count: usize,
    pub total_plays: i64,
    pub top_track: String,
    pub top_artist: String,
}

// ── Top-level container ───────────────────────────────────────────────────────

#[derive(Serialize, Debug)]
pub struct DashboardStats {
    // Overview
    pub total_tracks: usize,
    pub unique_artists: usize,
    pub unique_albums: usize,
    pub total_play_count: i64,
    pub total_played_hours: f64,
    pub total_library_hours: f64,
    pub obsession: Option<TrackStat>,

    // Overview extras
    pub rating_distribution: Vec<RatingBucket>,
    pub recently_added: Vec<TrackStat>,

    // Artists
    pub top_artists_by_plays: Vec<ArtistPlayStat>,
    pub top_artists_by_albums: Vec<ArtistAlbumStat>,
    /// Top 10 tracks per artist (for the top-15 artists only).
    pub artist_tracks: HashMap<String, Vec<TrackStat>>,

    // Tracks
    pub top_tracks_by_plays: Vec<TrackStat>,

    // Genres & Eras
    pub genre_breakdown: Vec<GenreStat>,
    pub decade_breakdown: Vec<DecadeStat>,
    pub tracks_added_per_year: Vec<YearStat>,

    // Five stars / Skip shame
    pub five_star_tracks: Vec<TrackStat>,
    pub skip_shame: Vec<SkipStat>,

    // New tabs
    pub playlists: Vec<PlaylistStat>,
    pub never_played: Vec<NeverPlayedTrack>,
    pub fav_artists: Vec<FavArtistStats>,
    pub other_media: Vec<OtherMediaGroup>,
}

// ── Computation ───────────────────────────────────────────────────────────────

pub fn compute_stats(library: &Library) -> DashboardStats {
    // ── Single pass over tracks ──────────────────────────────────────────────
    let mut artist_plays: HashMap<String, (i64, usize)> = HashMap::new();
    let mut artist_albums: HashMap<String, HashSet<String>> = HashMap::new();
    let mut genre_map: HashMap<String, (i64, usize)> = HashMap::new();
    let mut decade_map: HashMap<i64, (i64, usize)> = HashMap::new();
    let mut year_added_map: HashMap<i32, usize> = HashMap::new();

    let mut total_play_count: i64 = 0;
    let mut total_played_ms: i64 = 0;
    let mut total_library_ms: i64 = 0;
    let mut unique_albums_set: HashSet<String> = HashSet::new();
    let mut unique_artists_set: HashSet<String> = HashSet::new();

    let mut track_stats: Vec<TrackStat> = Vec::new();
    let mut skip_stats: Vec<SkipStat> = Vec::new();
    let mut five_star_stats: Vec<TrackStat> = Vec::new();
    let mut never_played: Vec<NeverPlayedTrack> = Vec::new();

    // Rating buckets: index = stars (0–5)
    let mut rating_counts = [0usize; 6];

    // Date-sorted buffer for recently_added: (date_str, TrackStat)
    let mut dated_tracks: Vec<(String, TrackStat)> = Vec::new();

    for track in library.tracks.values() {
        let plays       = track.play_count.unwrap_or(0);
        let skips       = track.skip_count.unwrap_or(0);
        let duration_ms = track.total_time.unwrap_or(0);
        let rating      = track.rating.unwrap_or(0);
        let name   = track.name.clone().unwrap_or_else(|| "Unknown Track".to_string());
        let artist = track.artist.clone().unwrap_or_else(|| "Unknown Artist".to_string());
        let album  = track.album.clone().unwrap_or_else(|| "Unknown Album".to_string());
        let genre  = track.genre.clone().unwrap_or_else(|| "Unknown".to_string());

        total_play_count += plays;
        total_played_ms  += plays * duration_ms;
        total_library_ms += duration_ms;

        if track.artist.as_ref().map(|a| !a.is_empty()).unwrap_or(false) {
            unique_artists_set.insert(artist.clone());
        }
        if track.album.as_ref().map(|a| !a.is_empty()).unwrap_or(false) {
            unique_albums_set.insert(album.clone());
        }

        // Artist plays / albums
        let e = artist_plays.entry(artist.clone()).or_insert((0, 0));
        e.0 += plays;
        e.1 += 1;
        artist_albums.entry(artist.clone()).or_default().insert(album.clone());

        // Genre
        let ge = genre_map.entry(genre).or_insert((0, 0));
        ge.0 += plays;
        ge.1 += 1;

        // Decade
        if let Some(year) = track.year {
            let decade = (year / 10) * 10;
            let de = decade_map.entry(decade).or_insert((0, 0));
            de.0 += plays;
            de.1 += 1;
        }

        // Year added
        if let Some(date) = &track.date_added {
            let xml_str = date.to_xml_format();
            if xml_str.len() >= 4 {
                if let Ok(y) = xml_str[..4].parse::<i32>() {
                    *year_added_map.entry(y).or_insert(0) += 1;
                }
            }
        }

        // Rating distribution (Apple: 0=unrated, 20=★, 40=★★, 60=★★★, 80=★★★★, 100=★★★★★)
        let stars: usize = match rating {
            0       => 0,
            1..=20  => 1,
            21..=40 => 2,
            41..=60 => 3,
            61..=80 => 4,
            _       => 5,
        };
        rating_counts[stars] += 1;

        // Build the shared TrackStat
        let ts = TrackStat { name: name.clone(), artist: artist.clone(), album: album.clone(), plays, total_time_ms: duration_ms, rating };

        if rating >= 100 { five_star_stats.push(ts.clone()); }

        if plays >= 5 && skips > 0 {
            skip_stats.push(SkipStat {
                name: name.clone(), artist: artist.clone(),
                plays, skips, skip_ratio: skips as f64 / plays as f64,
            });
        }

        if plays == 0 {
            let year_added = track.date_added.as_ref().and_then(|d| {
                let s = d.to_xml_format();
                s.get(..4)?.parse::<i32>().ok()
            });
            never_played.push(NeverPlayedTrack { name: name.clone(), artist: artist.clone(), album: album.clone(), year_added });
        }

        // Recently added: keep all with a date, sort later
        if let Some(date) = &track.date_added {
            dated_tracks.push((date.to_xml_format(), ts.clone()));
        }

        track_stats.push(ts);
    }

    // ── Derived: top artists by albums (before consuming artist_plays) ────────
    let mut top_artists_by_albums: Vec<ArtistAlbumStat> = artist_albums
        .iter()
        .map(|(artist, albums)| {
            let track_count = artist_plays.get(artist).map(|(_, c)| *c).unwrap_or(0);
            ArtistAlbumStat { artist: artist.clone(), album_count: albums.len(), track_count }
        })
        .collect();
    top_artists_by_albums.sort_by(|a, b| b.album_count.cmp(&a.album_count));
    top_artists_by_albums.truncate(10);

    // ── Top 15 artists by plays ───────────────────────────────────────────────
    let mut top_artists_by_plays: Vec<ArtistPlayStat> = artist_plays
        .into_iter()
        .map(|(artist, (plays, track_count))| ArtistPlayStat { artist, plays, track_count })
        .collect();
    top_artists_by_plays.sort_by(|a, b| b.plays.cmp(&a.plays));
    top_artists_by_plays.truncate(15);

    // ── Artist tracks (top 10 per top-15 artist) ─────────────────────────────
    let top_artist_set: HashSet<&str> = top_artists_by_plays.iter().map(|a| a.artist.as_str()).collect();
    let mut artist_tracks: HashMap<String, Vec<TrackStat>> = HashMap::new();
    for track in library.tracks.values() {
        let artist = track.artist.clone().unwrap_or_else(|| "Unknown Artist".to_string());
        if top_artist_set.contains(artist.as_str()) {
            artist_tracks.entry(artist.clone()).or_default().push(TrackStat {
                name: track.name.clone().unwrap_or_else(|| "Unknown Track".to_string()),
                artist,
                album: track.album.clone().unwrap_or_else(|| "Unknown Album".to_string()),
                plays: track.play_count.unwrap_or(0),
                total_time_ms: track.total_time.unwrap_or(0),
                rating: track.rating.unwrap_or(0),
            });
        }
    }
    for tracks in artist_tracks.values_mut() {
        tracks.sort_by(|a, b| b.plays.cmp(&a.plays));
        tracks.truncate(10);
    }

    // ── Top 15 tracks by play count ───────────────────────────────────────────
    track_stats.sort_by(|a, b| b.plays.cmp(&a.plays));
    let obsession = track_stats.first().cloned();
    let top_tracks_by_plays: Vec<TrackStat> = track_stats.into_iter().take(15).collect();

    // ── Genre / decade / year breakdowns ─────────────────────────────────────
    let mut genre_breakdown: Vec<GenreStat> = genre_map
        .into_iter()
        .map(|(genre, (plays, track_count))| GenreStat { genre, plays, track_count })
        .collect();
    genre_breakdown.sort_by(|a, b| b.plays.cmp(&a.plays));

    let mut decade_breakdown: Vec<DecadeStat> = decade_map
        .into_iter()
        .map(|(decade, (plays, track_count))| DecadeStat { decade, plays, track_count })
        .collect();
    decade_breakdown.sort_by_key(|d| d.decade);

    let mut tracks_added_per_year: Vec<YearStat> = year_added_map
        .into_iter()
        .map(|(year, track_count)| YearStat { year, track_count })
        .collect();
    tracks_added_per_year.sort_by_key(|y| y.year);

    // ── Rating distribution ───────────────────────────────────────────────────
    let rating_distribution: Vec<RatingBucket> = (0u8..=5)
        .map(|s| RatingBucket { stars: s, count: rating_counts[s as usize] })
        .collect();

    // ── Recently added (top 20 by date) ──────────────────────────────────────
    dated_tracks.sort_by(|a, b| b.0.cmp(&a.0));
    let recently_added: Vec<TrackStat> = dated_tracks.into_iter().map(|(_, ts)| ts).take(20).collect();

    // ── Never played ─────────────────────────────────────────────────────────
    never_played.sort_by(|a, b| a.artist.cmp(&b.artist).then(a.name.cmp(&b.name)));

    // ── Five star / skip shame ────────────────────────────────────────────────
    five_star_stats.sort_by(|a, b| b.plays.cmp(&a.plays));
    skip_stats.sort_by(|a, b| b.skip_ratio.partial_cmp(&a.skip_ratio).unwrap_or(std::cmp::Ordering::Equal));

    // ── Playlists ─────────────────────────────────────────────────────────────
    let mut playlists: Vec<PlaylistStat> = library.playlists.iter()
        .filter(|p| {
            !p.master.unwrap_or(false)
                && p.distinguished_kind.is_none()
                && !p.folder.unwrap_or(false)
                && !p.items.is_empty()
        })
        .filter_map(|p| {
            let name = p.name.clone()?;
            let mut total_plays: i64 = 0;
            let mut top_plays: i64 = -1;
            let mut top_track = String::new();
            let mut top_artist = String::new();

            for item in &p.items {
                if let Some(tid) = item.track_id {
                    if let Some(t) = library.tracks.get(&tid.to_string()) {
                        let plays = t.play_count.unwrap_or(0);
                        total_plays += plays;
                        if plays > top_plays {
                            top_plays = plays;
                            top_track  = t.name.clone().unwrap_or_default();
                            top_artist = t.artist.clone().unwrap_or_default();
                        }
                    }
                }
            }

            Some(PlaylistStat {
                name,
                track_count: p.items.len(),
                total_plays,
                top_track,
                top_artist,
            })
        })
        .collect();
    playlists.sort_by(|a, b| b.total_plays.cmp(&a.total_plays));

    // ── Favourite artists ─────────────────────────────────────────────────────
    let fav_names = ["Nine Inch Nails", "Type O Negative"];
    let fav_artists: Vec<FavArtistStats> = fav_names.iter().map(|&target| {
        let mut album_map: HashMap<String, Vec<TrackStat>> = HashMap::new();
        for track in library.tracks.values() {
            let artist = track.artist.clone().unwrap_or_default();
            if artist.eq_ignore_ascii_case(target) {
                let album = track.album.clone().unwrap_or_else(|| "Unknown Album".to_string());
                let ts = TrackStat {
                    name: track.name.clone().unwrap_or_else(|| "Unknown Track".to_string()),
                    artist: artist.clone(),
                    album: album.clone(),
                    plays: track.play_count.unwrap_or(0),
                    total_time_ms: track.total_time.unwrap_or(0),
                    rating: track.rating.unwrap_or(0),
                };
                album_map.entry(album).or_default().push(ts);
            }
        }
        let total_tracks: usize = album_map.values().map(|v| v.len()).sum();
        let total_plays: i64 = album_map.values().flat_map(|v| v.iter()).map(|t| t.plays).sum();
        let mut five_star_tracks: Vec<TrackStat> = album_map.values()
            .flat_map(|v| v.iter())
            .filter(|t| t.rating >= 100)
            .cloned()
            .collect();
        five_star_tracks.sort_by(|a, b| b.plays.cmp(&a.plays));
        let five_star_count = five_star_tracks.len();
        let mut albums: Vec<FavAlbum> = album_map.into_iter().map(|(name, mut tracks)| {
            tracks.sort_by(|a, b| b.plays.cmp(&a.plays));
            let track_count = tracks.len();
            let total_plays = tracks.iter().map(|t| t.plays).sum();
            FavAlbum { name, track_count, total_plays, tracks }
        }).collect();
        albums.sort_by(|a, b| b.total_plays.cmp(&a.total_plays));
        FavArtistStats { artist: target.to_string(), total_tracks, total_plays, five_star_count, five_star_tracks, albums }
    }).collect();

    // ── Other media (audiobooks, comedy, spoken word) ─────────────────────────
    fn is_other_media(genre: &str) -> bool {
        let g = genre.to_lowercase();
        g.contains("audiobook") || g.contains("comedy") || g.contains("spoken") || g.contains("humor")
    }
    let mut other_media_map: HashMap<String, HashMap<String, Vec<TrackStat>>> = HashMap::new();
    for track in library.tracks.values() {
        let genre = track.genre.clone().unwrap_or_default();
        if !is_other_media(&genre) { continue; }
        let album = track.album.clone().unwrap_or_else(|| "Unknown Album".to_string());
        let ts = TrackStat {
            name: track.name.clone().unwrap_or_else(|| "Unknown Track".to_string()),
            artist: track.artist.clone().unwrap_or_else(|| "Unknown Artist".to_string()),
            album: album.clone(),
            plays: track.play_count.unwrap_or(0),
            total_time_ms: track.total_time.unwrap_or(0),
            rating: track.rating.unwrap_or(0),
        };
        other_media_map.entry(genre).or_default().entry(album).or_default().push(ts);
    }
    let genre_order = ["Audiobook", "Comedy", "Standup Comedy"];
    let mut other_media: Vec<OtherMediaGroup> = other_media_map.into_iter().map(|(genre, album_map)| {
        let mut albums: Vec<FavAlbum> = album_map.into_iter().map(|(name, mut tracks)| {
            tracks.sort_by(|a, b| a.name.cmp(&b.name));
            let track_count = tracks.len();
            let total_plays = tracks.iter().map(|t| t.plays).sum();
            FavAlbum { name, track_count, total_plays, tracks }
        }).collect();
        albums.sort_by(|a, b| b.total_plays.cmp(&a.total_plays));
        let track_count = albums.iter().map(|a| a.track_count).sum();
        let total_plays = albums.iter().map(|a| a.total_plays).sum();
        OtherMediaGroup { genre, track_count, total_plays, albums }
    }).collect();
    other_media.sort_by_key(|g| {
        genre_order.iter().position(|&o| o.eq_ignore_ascii_case(&g.genre)).unwrap_or(99)
    });

    DashboardStats {
        total_tracks: library.tracks.len(),
        unique_artists: unique_artists_set.len(),
        unique_albums: unique_albums_set.len(),
        total_play_count,
        total_played_hours: total_played_ms as f64 / 3_600_000.0,
        total_library_hours: total_library_ms as f64 / 3_600_000.0,
        obsession,
        rating_distribution,
        recently_added,
        top_artists_by_plays,
        top_artists_by_albums,
        artist_tracks,
        top_tracks_by_plays,
        genre_breakdown,
        decade_breakdown,
        tracks_added_per_year,
        five_star_tracks: five_star_stats,
        skip_shame: skip_stats,
        playlists,
        never_played,
        fav_artists,
        other_media,
    }
}
