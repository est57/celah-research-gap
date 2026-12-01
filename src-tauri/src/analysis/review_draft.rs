//! Citations for AI-written review paragraphs. The model may only cite the numbered
//! documents it was given ([1], [2, 3]); every marker is replaced here by an author-year
//! citation built from the collection, and unknown numbers are dropped, so no reference
//! can be invented.

pub struct Cited {
    /// "Rahman et al., 2024"
    pub short: String,
    /// "Rahman M; Chen L; +3 (2024). Title. Source. https://doi.org/..."
    pub full: String,
}

/// Family name of one author: the part before the comma in "El Zeinaty, C.", else the
/// first word in "Rahman M".
fn family(name: &str) -> String {
    let name = name.trim();
    let family = match name.split_once(',') {
        Some((f, _)) => f.trim(),
        None => name.split_whitespace().next().unwrap_or(""),
    };
    if family.is_empty() { "Anonim".into() } else { family.to_string() }
}

/// APA-style author list: "A, B, & C"; after 20 names the rest are cut with "...".
fn author_list(names: &[&str]) -> String {
    match names {
        [] => "Anonim".into(),
        [one] => (*one).to_string(),
        _ if names.len() > 20 => format!("{}, ... {}", names[..19].join(", "), names[names.len() - 1]),
        _ => format!("{}, & {}", names[..names.len() - 1].join(", "), names[names.len() - 1]),
    }
}

/// `authors` is the full list separated by ";" (from paper_authors), in byline order.
pub fn cite(authors: &str, year: Option<i32>, title: &str, source: Option<&str>, doi: Option<&str>) -> Cited {
    let names: Vec<&str> = authors.split(';').map(str::trim).filter(|n| !n.is_empty() && !n.starts_with('+')).collect();
    let who = match names.as_slice() {
        [] => "Anonim".to_string(),
        [a] => family(a),
        [a, b] => format!("{} & {}", family(a), family(b)),
        [a, ..] => format!("{} et al.", family(a)),
    };
    let y = year.map(|y| y.to_string()).unwrap_or_else(|| "t.t.".into());
    let mut full = format!("{} ({y}). {title}.", author_list(&names));
    if let Some(s) = source.filter(|s| !s.is_empty()) { full.push_str(&format!(" {s}.")); }
    if let Some(d) = doi { full.push_str(&format!(" https://doi.org/{d}")); }
    Cited { short: format!("{who}, {y}"), full }
}

/// Citation, title and the first 900 characters of the abstract of one document. The full
/// byline comes from paper_authors; the short display form is the fallback.
pub fn load(conn: &rusqlite::Connection, id: i64) -> rusqlite::Result<(Cited, String, String)> {
    conn.query_row(
        "SELECT COALESCE((SELECT group_concat(name, '; ') FROM (SELECT name FROM main.paper_authors a WHERE a.paper_id = papers.id ORDER BY a.position)), authors),
                year, title, source_name, doi, substr(COALESCE(abstract, ''), 1, 900) FROM papers WHERE id = ?1",
        [id],
        |r| {
            let (authors, year, title): (String, Option<i32>, String) = (r.get(0)?, r.get(1)?, r.get(2)?);
            let (source, doi, abs): (Option<String>, Option<String>, String) = (r.get(3)?, r.get(4)?, r.get(5)?);
            Ok((cite(&authors, year, &title, source.as_deref(), doi.as_deref()), title, abs))
        },
    )
}

/// Replaces "[1]", "[2, 3]" and "[1][4]" by "(A, 2020; B, 2021)". Returns the text and
/// the 1-based numbers that were actually cited, in first-use order.
pub fn resolve(text: &str, cited: &[Cited]) -> (String, Vec<usize>) {
    let mut out = String::new();
    let mut used: Vec<usize> = Vec::new();
    let mut rest = text;
    while let Some(open) = rest.find('[') {
        out.push_str(&rest[..open]);
        let after = &rest[open..];
        // A run of adjacent bracket groups becomes one parenthetical citation.
        let mut nums: Vec<usize> = Vec::new();
        let mut cursor = after;
        while let Some(close) = cursor.strip_prefix('[').and_then(|c| c.find(']')) {
            let inner = &cursor[1..close + 1];
            if !inner.chars().all(|c| c.is_ascii_digit() || c == ',' || c == ' ' || c == '-') { break; }
            nums.extend(inner.split(',').filter_map(|n| n.trim().parse::<usize>().ok()).filter(|&n| n >= 1 && n <= cited.len()));
            cursor = &cursor[close + 2..];
        }
        if cursor.len() == after.len() {
            out.push('[');
            rest = &after[1..];
            continue;
        }
        nums.dedup();
        if !nums.is_empty() {
            let parts: Vec<&str> = nums.iter().map(|&n| cited[n - 1].short.as_str()).collect();
            out.push_str(&format!("({})", parts.join("; ")));
            for n in nums { if !used.contains(&n) { used.push(n); } }
        }
        rest = cursor;
    }
    out.push_str(rest);
    (out.replace(" .", ".").replace("  ", " "), used)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turns_numbers_into_author_year_and_drops_unknown_ones() {
        let c = vec![
            cite("Rahman, M.; Chen, L.; El Zeinaty, C.", Some(2024), "Cough audio", Some("Sci Rep"), Some("10.1/x")),
            cite("Lee K; Park J", Some(2021), "TB images", None, None),
            cite("Singh A", None, "Policy", None, None),
        ];
        let (t, used) = resolve("Audio works [1]. Images too [2, 3][9]. See [x] and [1].", &c);
        assert_eq!(t, "Audio works (Rahman et al., 2024). Images too (Lee & Park, 2021; Singh, t.t.). See [x] and (Rahman et al., 2024).");
        assert_eq!(used, vec![1, 2, 3]);
        assert_eq!(c[0].full, "Rahman, M., Chen, L., & El Zeinaty, C. (2024). Cough audio. Sci Rep. https://doi.org/10.1/x");
        assert_eq!(cite("El Zeinaty, C.; Hamidouche, W.; Roux, A.", Some(2025), "T", None, None).short, "El Zeinaty et al., 2025");
    }
}
