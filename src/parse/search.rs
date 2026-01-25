use scraper::{Html, Selector};

use crate::error::{AmdmError, Result};
use crate::model::search::*;
use crate::model::types::*;

fn sel(s: &str) -> Result<Selector> {
    Selector::parse(s).map_err(|_| AmdmError::Selector(s.into()))
}

/// Parse href containing /akkordi/{artist}/{song_id}/{song_slug}/
/// Works with both relative (/akkordi/...) and absolute (https://amdm.ru/akkordi/...) URLs
fn parse_song_href(href: &str) -> Option<(String, u64, String)> {
    let parts: Vec<&str> = href.trim_matches('/').split('/').collect();
    let akkordi_pos = parts.iter().position(|&p| p == "akkordi")?;
    let rest = &parts[akkordi_pos + 1..];
    if rest.len() < 3 {
        return None;
    }
    let artist = rest[0].to_string();
    let id: u64 = rest[1].parse().ok()?;
    let slug = rest[2].to_string();
    Some((artist, id, slug))
}

pub fn parse_search_page(html: &str, query: &str) -> Result<SearchResults> {
    let doc = Html::parse_document(html);

    let mut results = Vec::new();

    // Parse result rows from table
    let row_sel = sel("td.artist_name")?;
    let a_sel = sel("a")?;
    let img_sel = sel("td.photo img")?;
    let idx_sel = sel("td.i")?;

    let table_sel = sel("table")?;
    let tr_sel = sel("tr")?;

    if let Some(table) = doc.select(&table_sel).next() {
        for (row_idx, tr) in table.select(&tr_sel).enumerate() {
            // Skip header row
            if row_idx == 0 {
                continue;
            }

            let index = tr
                .select(&idx_sel)
                .next()
                .map(|el| {
                    el.text()
                        .collect::<String>()
                        .trim()
                        .trim_end_matches('.')
                        .parse::<u32>()
                        .unwrap_or((row_idx) as u32)
                })
                .unwrap_or(row_idx as u32);

            let thumbnail = tr
                .select(&img_sel)
                .next()
                .and_then(|img| img.value().attr("src").map(|s| s.to_string()));

            let artist_name_td = match tr.select(&row_sel).next() {
                Some(td) => td,
                None => continue,
            };

            let links: Vec<_> = artist_name_td.select(&a_sel).collect();
            if links.len() < 2 {
                continue;
            }

            let artist_link = links[0];
            let song_link = links[1];

            let artist_name = artist_link.text().collect::<String>().trim().to_string();
            let artist_href = artist_link.value().attr("href").unwrap_or("");
            // Extract slug: last non-empty segment after "akkordi" in the path
            let artist_slug_str = {
                let parts: Vec<&str> = artist_href.trim_matches('/').split('/').collect();
                parts
                    .iter()
                    .position(|&p| p == "akkordi")
                    .and_then(|i| parts.get(i + 1))
                    .unwrap_or(&"")
                    .to_string()
            };

            let song_title = song_link.text().collect::<String>().trim().to_string();
            let song_href = song_link.value().attr("href").unwrap_or("");

            let (_, song_id_num, song_slug_str) = match parse_song_href(song_href) {
                Some(v) => v,
                None => continue,
            };

            let artist_slug = match ArtistSlug::try_new(artist_slug_str) {
                Ok(s) => s,
                Err(_) => continue,
            };
            let song_id = match SongId::try_new(song_id_num) {
                Ok(s) => s,
                Err(_) => continue,
            };
            let song_slug = match SongSlug::try_new(song_slug_str) {
                Ok(s) => s,
                Err(_) => continue,
            };

            results.push(SearchResult {
                index,
                artist_name,
                artist_slug,
                artist_thumbnail: thumbnail,
                song_title,
                song_id,
                song_slug,
            });
        }
    }

    // Parse pagination
    let pages_sel = sel("ul.nav-pages")?;
    let li_sel = sel("li")?;

    let mut current_page = 1u32;
    let mut available_pages = Vec::new();
    let mut has_next = false;
    let mut has_prev = false;

    if let Some(pages_ul) = doc.select(&pages_sel).next() {
        for li in pages_ul.select(&li_sel) {
            let text = li.text().collect::<String>().trim().to_string();
            let has_link = li.select(&a_sel).next().is_some();

            if text == "→" {
                has_next = true;
            } else if text == "←" {
                has_prev = true;
            } else if let Ok(num) = text.parse::<u32>() {
                if !has_link {
                    current_page = num;
                }
                available_pages.push(num);
            }
        }
    }

    // Parse total results count
    let full_text = doc.root_element().text().collect::<String>();
    let total_results = full_text
        .lines()
        .find(|l| l.contains("Найдено"))
        .and_then(|line| {
            // Extract number after "Найдено"
            let after = line.split("Найдено").nth(1)?;
            let num_str: String = after.chars().filter(|c| c.is_ascii_digit()).collect();
            num_str.parse::<u64>().ok()
        });

    Ok(SearchResults {
        query: query.to_string(),
        results,
        pagination: Pagination {
            current_page,
            available_pages,
            has_next,
            has_prev,
            total_results,
        },
    })
}
