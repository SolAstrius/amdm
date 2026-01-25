use amdm::display::{ArtistDisplay, SearchDisplay, SongDisplay};
#[cfg(feature = "stress")]
use amdm::display::MeterDisplay;
#[cfg(feature = "stress")]
use amdm::stress::{self, StressEngine};
#[cfg(feature = "stress")]
use amdm::stress::meter;
use amdm::{AmdmClient, AmdmError, ArtistSlug};
#[cfg(feature = "stress")]
use amdm::Song;

#[tokio::main]
async fn main() -> amdm::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();

    let json = args.iter().any(|a| a == "--json");
    #[cfg(feature = "stress")]
    let with_stress = args.iter().any(|a| a == "--stress");
    #[cfg(feature = "stress")]
    let with_meter = args.iter().any(|a| a == "--meter");

    let args: Vec<&str> = args
        .iter()
        .filter(|a| *a != "--json" && *a != "--stress" && *a != "--meter")
        .map(|s| s.as_str())
        .collect();

    if args.is_empty() {
        eprintln!("Usage:");
        eprintln!("  amdm <query>              — search for songs");
        eprintln!("  amdm show <query> [N]     — search and show Nth result (default: 1)");
        eprintln!("  amdm artist <slug>        — fetch artist page");
        eprintln!();
        eprintln!("Flags:");
        eprintln!("  --json    output raw JSON");
        #[cfg(feature = "stress")]
        {
            eprintln!("  --stress  add stress marks to lyrics (downloads models on first use)");
            eprintln!("  --meter   show syllable stress patterns (implies --stress)");
        }
        std::process::exit(1);
    }

    let client = AmdmClient::new()?;

    match args[0] {
        "show" if args.len() >= 2 => {
            // Last arg might be a number (result index), rest is the query
            let (query_parts, pick) = match args.last().unwrap().parse::<usize>() {
                Ok(n) if args.len() >= 3 => (&args[1..args.len() - 1], n),
                _ => (&args[1..], 1),
            };
            let query = query_parts.join(" ");

            eprintln!("Searching \u{ab}{query}\u{bb}...");
            let results = client.search(&query, 1).await?;

            if results.results.is_empty() {
                eprintln!("No results found.");
                std::process::exit(1);
            }

            let idx = pick.saturating_sub(1);
            let result = results.results.get(idx).ok_or_else(|| {
                AmdmError::Validation(format!(
                    "result #{pick} out of range (got {} results)",
                    results.results.len()
                ))
            })?;

            eprintln!(
                "Fetching {} \u{2014} {}...",
                result.artist_name, result.song_title
            );
            #[allow(unused_mut)]
            let mut song = client.song_from_result(result).await?;

            #[cfg(feature = "stress")]
            let stressed_lines = {
                let need_stress = with_stress || with_meter;
                if need_stress {
                    let mut engine = load_stress_engine(&client).await?;
                    let lines = collect_stressed(&mut song, &mut engine);
                    apply_stressed_lyrics(&mut song, &lines);
                    Some(lines)
                } else {
                    None
                }
            };

            if json {
                println!("{}", serde_json::to_string_pretty(&song).unwrap());
            } else {
                print!("{}", SongDisplay(&song));
            }

            #[cfg(feature = "stress")]
            if with_meter {
                if let Some(ref lines) = stressed_lines {
                    let strs: Vec<&str> = lines.iter().map(|s| s.as_str()).collect();
                    let rhythm = meter::analyze_song(&strs);
                    println!();
                    print!("{}", MeterDisplay(&song, &rhythm));
                }
            }
        }
        "artist" if args.len() >= 2 => {
            let slug = ArtistSlug::try_new(args[1])
                .map_err(|e| AmdmError::Validation(format!("invalid artist slug: {e}")))?;
            let page = client.artist(slug).await?;
            if json {
                println!("{}", serde_json::to_string_pretty(&page).unwrap());
            } else {
                print!("{}", ArtistDisplay(&page));
            }
        }
        _ => {
            let query = args.join(" ");
            let results = client.search(&query, 1).await?;
            if json {
                println!("{}", serde_json::to_string_pretty(&results).unwrap());
            } else {
                print!("{}", SearchDisplay(&results));
            }
        }
    }

    Ok(())
}

#[cfg(feature = "stress")]
async fn load_stress_engine(
    _client: &AmdmClient,
) -> Result<StressEngine, AmdmError> {
    // Reuse a basic reqwest client for downloading models
    let dl_client = reqwest::Client::new();
    let base = stress::download::ensure_models(&dl_client)
        .await
        .map_err(|e| AmdmError::Validation(format!("model download failed: {e}")))?;

    StressEngine::load(&base)
        .map_err(|e| AmdmError::Validation(format!("model load failed: {e}")))
}

#[cfg(feature = "stress")]
/// Run the stress engine on all lyric lines. Returns the raw `+`-notation
/// stressed text for each non-empty lyric line (in order).
fn collect_stressed(song: &Song, engine: &mut StressEngine) -> Vec<String> {
    let mut out = Vec::new();
    for section in &song.sections {
        for line in &section.lines {
            if !line.lyrics.trim().is_empty() {
                out.push(engine.process(&line.lyrics));
            }
        }
    }
    out
}

#[cfg(feature = "stress")]
/// Write the stressed text (converted to combining acute) back into the song.
fn apply_stressed_lyrics(song: &mut Song, stressed: &[String]) {
    let mut idx = 0;
    for section in &mut song.sections {
        for line in &mut section.lines {
            if !line.lyrics.trim().is_empty() {
                if let Some(s) = stressed.get(idx) {
                    line.lyrics = stress::stress_marks_to_acute(s);
                }
                idx += 1;
            }
        }
    }
}
