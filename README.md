# amdm-rs

Rust client for [amdm.ru](https://amdm.ru) (Russian guitar chord database) with Russian lyrics stress marking and meter analysis.

## Features

- Fetch songs, search results, and artist pages from amdm.ru
- Parse guitar chords with transposition support
- Russian stress mark annotation using neural networks (ONNX models)
- Syllable meter analysis for Russian poetry/lyrics

## CLI Usage

```bash
# Search for songs
amdm "кино группа крови"

# Show full lyrics with chords
amdm show "кино группа крови"

# Show Nth search result
amdm show "кино" 3

# Fetch artist page
amdm artist kino

# Output as JSON
amdm show "кино" --json

# Add stress marks to lyrics (downloads models on first use)
amdm show "кино группа крови" --stress

# Show meter analysis
amdm show "кино группа крови" --meter
```

## Library Usage

```rust
use amdm_rs::{AmdmClient, Result};

#[tokio::main]
async fn main() -> Result<()> {
    let client = AmdmClient::new()?;

    // Search for songs
    let results = client.search("кино", 1).await?;

    // Fetch a song
    if let Some(result) = results.results.first() {
        let song = client.song_from_result(result).await?;
        println!("{} - {}", song.meta.artist_name, song.meta.song_title);

        for section in &song.sections {
            for line in &section.lines {
                println!("{}", line.lyrics);
            }
        }
    }

    Ok(())
}
```

## Stress Marking

The stress engine uses ONNX models from the [ruaccent](https://huggingface.co/ruaccent/accentuator) project. Models are downloaded automatically to your system cache directory on first use (~50MB).

```rust
use amdm_rs::stress::StressEngine;

let mut engine = StressEngine::load(&model_path)?;
let stressed = engine.process("привет мир");
// Output: "прив+ет м+ир" (+ marks stressed vowels)
```

## License

MIT
