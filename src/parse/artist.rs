use scraper::{Html, Selector};

use crate::error::{AmdmError, Result};
use crate::model::artist::*;
use crate::model::types::*;

fn sel(s: &str) -> Result<Selector> {
    Selector::parse(s).map_err(|_| AmdmError::Selector(s.into()))
}

fn parse_song_href(href: &str) -> Option<(u64, String)> {
    let parts: Vec<&str> = href.trim_matches('/').split('/').collect();
    let akkordi_pos = parts.iter().position(|&p| p == "akkordi")?;
    let rest = &parts[akkordi_pos + 1..];
    if rest.len() < 3 {
        return None;
    }
    let id: u64 = rest[1].parse().ok()?;
    let slug = rest[2].to_string();
    Some((id, slug))
}

pub fn parse_artist_page(html: &str, slug: ArtistSlug) -> Result<ArtistPage> {
    let doc = Html::parse_document(html);

    // Parse artist name from h1
    let h1_sel = sel("h1")?;
    let name = doc
        .select(&h1_sel)
        .next()
        .map(|el| el.text().collect::<String>().trim().to_string())
        .unwrap_or_default();

    // Check for copyright removal notice
    let full_text = doc.root_element().text().collect::<String>();
    let copyright_removed = full_text.contains("удалены по требованию правообладателя");

    // Parse popular songs table
    let table_sel = sel(".b-artist-popular-songs table tr")?;
    let a_sel = sel("a")?;
    let td_sel = sel("td")?;

    let mut songs = Vec::new();

    for (i, tr) in doc.select(&table_sel).enumerate() {
        // Skip header row
        if i == 0 {
            continue;
        }

        let tds: Vec<_> = tr.select(&td_sel).collect();
        if tds.is_empty() {
            continue;
        }

        // First td: song link
        let song_link = match tds[0].select(&a_sel).next() {
            Some(a) => a,
            None => continue,
        };
        let title = song_link.text().collect::<String>().trim().to_string();
        let href = song_link.value().attr("href").unwrap_or("");
        let (song_id_num, song_slug_str) = match parse_song_href(href) {
            Some(v) => v,
            None => continue,
        };

        let song_id = match SongId::try_new(song_id_num) {
            Ok(id) => id,
            Err(_) => continue,
        };
        let song_slug = match SongSlug::try_new(song_slug_str) {
            Ok(s) => s,
            Err(_) => continue,
        };

        // Second td: video icon
        let has_video = tds
            .get(1)
            .is_some_and(|td| td.html().contains("<i") || td.html().contains("<img"));

        // Third td: view count
        let views = tds.get(2).and_then(|td| {
            let text = td.text().collect::<String>();
            let cleaned: String = text.trim().chars().filter(|c| c.is_ascii_digit()).collect();
            cleaned.parse::<u64>().ok().map(ViewCount::new)
        });

        songs.push(ArtistSong {
            title,
            song_id,
            song_slug,
            has_video,
            views,
        });
    }

    Ok(ArtistPage {
        name,
        slug,
        songs,
        copyright_removed,
    })
}
