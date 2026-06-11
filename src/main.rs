mod parser;
mod render;
mod stats;

use std::fs;
use std::path::PathBuf;
use std::time::Instant;

use anyhow::Context;
use clap::Parser;

/// Candidate default locations, checked in order.
const DEFAULT_PATHS: &[&str] = &[
    "~/Music/Music/Music Library.xml",       // Apple Music (macOS Catalina+)
    "~/Music/iTunes/iTunes Music Library.xml", // iTunes (legacy)
];

#[derive(Parser)]
#[command(
    name = "music-vault",
    about = "Generate an HTML dashboard from your Apple Music Library.xml",
    after_help = "EXPORTING YOUR LIBRARY:\n  \
        Apple Music no longer exports Library.xml automatically. To generate it:\n  \
        \n  \
        1. Open Music.app\n  \
        2. In the menu bar choose: File → Library → Export Library…\n  \
        3. Save the file (default name: Library.xml)\n  \
        4. Pass the path to this tool, or place it in the current directory\n  \
        \n  \
        NOTE: \"Share Library\" and iCloud Music Library must not interfere;\n  \
        if the export option is greyed out, disable iCloud Music Library first\n  \
        (Music → Settings → General → uncheck iCloud Music Library)."
)]
struct Cli {
    /// Path to Library.xml exported from Apple Music / iTunes.
    /// Defaults to ~/Music/Music/Music Library.xml if not provided.
    path: Option<PathBuf>,
}

fn resolve_path(arg: Option<PathBuf>) -> anyhow::Result<PathBuf> {
    if let Some(p) = arg {
        return Ok(p);
    }
    // 1. Current working directory
    let cwd = PathBuf::from("Library.xml");
    if cwd.exists() {
        return Ok(cwd);
    }
    // 2. Well-known macOS locations
    let home = std::env::var("HOME").unwrap_or_default();
    for candidate in DEFAULT_PATHS {
        let p = PathBuf::from(candidate.replacen('~', &home, 1));
        if p.exists() {
            eprintln!("Using default library: {}", p.display());
            return Ok(p);
        }
    }
    anyhow::bail!(
        "No Library.xml found in current directory or default locations.\n  {}\nPass the path explicitly: music-vault <path>",
        DEFAULT_PATHS.join("\n  ")
    )
}

/// Shorten a path for display: replace $HOME with ~, then truncate the middle if still long.
fn short_path(path: &std::path::Path) -> String {
    let home = std::env::var("HOME").unwrap_or_default();
    let s = path.display().to_string();
    // Match "$HOME/" (not bare $HOME) so /Users/jaybird doesn't collapse to ~bird
    let s = if !home.is_empty() && s.starts_with(&format!("{home}/")) {
        format!("~{}", &s[home.len()..])
    } else {
        s
    };
    // If still over 60 chars, collapse the middle: ~/…/parent/file.xml
    if s.len() > 60 {
        let p = std::path::Path::new(&s);
        let file = p.file_name().and_then(|f| f.to_str()).unwrap_or(&s);
        let parent = p.parent().and_then(|p| p.file_name()).and_then(|f| f.to_str());
        match parent {
            Some(dir) => format!("~/…/{}/{}", dir, file),
            None => format!("~/…/{}", file),
        }
    } else {
        s
    }
}

fn peak_rss_mb() -> f64 {
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    {
        let mut usage = unsafe { std::mem::zeroed::<libc::rusage>() };
        if unsafe { libc::getrusage(libc::RUSAGE_SELF, &mut usage) } == 0 {
            // macOS reports ru_maxrss in bytes; Linux reports in kilobytes
            #[cfg(target_os = "macos")]
            return usage.ru_maxrss as f64 / 1_048_576.0;
            #[cfg(target_os = "linux")]
            return usage.ru_maxrss as f64 / 1_024.0;
        }
    }
    0.0
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let path = resolve_path(cli.path)?;

    if !path.exists() {
        anyhow::bail!("File not found: {}", path.display());
    }

    let t0 = Instant::now();

    eprintln!("Parsing library: {}", path.display());
    let (library, cache_hit) = parser::parse_library(&path)?;
    if cache_hit {
        eprintln!("  (loaded from binary cache)");
    }

    eprintln!("Computing stats...");
    let s = stats::compute_stats(&library);

    let html = render::render_html(&s)?;

    let output_path = "music_dashboard.html";
    fs::write(output_path, &html).context("Failed to write music_dashboard.html")?;

    let elapsed = t0.elapsed();
    let rss = peak_rss_mb();

    // Format elapsed as e.g. "1.23s" or "823ms"
    let elapsed_str = if elapsed.as_secs() >= 1 {
        format!("{:.2}s", elapsed.as_secs_f64())
    } else {
        format!("{}ms", elapsed.as_millis())
    };

    let played_h = s.total_played_hours;
    let library_h = s.total_library_hours;

    println!("  Library      {}", short_path(&path));
    println!("  Tracks       {} · {} artists · {} albums", s.total_tracks, s.unique_artists, s.unique_albums);
    println!("  Plays        {} total · {:.0}h played · {:.0}h in library", s.total_play_count, played_h, library_h);
    if let Some(t) = &s.obsession {
        println!("  Obsession    {} — {} ({} plays)", t.name, t.artist, t.plays);
    }
    println!("  Rated ★★★★★  {} tracks", s.five_star_tracks.len());
    println!();
    println!("  Output → {}", output_path);
    println!("  Done in {} · Peak RSS {:.1} MB", elapsed_str, rss);

    Ok(())
}
