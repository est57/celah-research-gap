//! Splits the text of a PDF page into sentences. Blocks (headings, paragraphs) are
//! separated by a blank line, lines within a block by a single line break.

const ABBREVIATIONS: [&str; 22] = [
    "al", "fig", "figs", "eq", "eqs", "e.g", "i.e", "vs", "no", "dr", "prof", "ref", "refs", "tab", "sec", "approx", "cf", "dkk", "hlm", "gbr", "mis", "st",
];

/// One line of running text: words hyphenated at a line end are joined again.
pub fn unwrap(block: &str) -> String {
    let mut out = String::with_capacity(block.len());
    for line in block.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let last = out.rsplit(' ').next().unwrap_or_default();
        if last.ends_with('-') && last.len() > 1 && line.starts_with(char::is_lowercase) {
            // "clini-/cal" loses its hyphen, "state-of-/the-art" keeps it.
            if last.matches('-').count() == 1 {
                out.pop();
            }
        } else if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(line);
    }
    out
}

/// Whether the full stop after `before` belongs to an abbreviation or an initial.
fn abbreviated(before: &str) -> bool {
    let word = before.rsplit(|c: char| c.is_whitespace() || c == '(' || c == '[').next().unwrap_or_default();
    let initial = word.chars().count() == 1 && word.chars().all(char::is_uppercase);
    initial || ABBREVIATIONS.contains(&word.to_lowercase().as_str())
}

/// Complete sentences of a block; text without closing punctuation (headings, table cells,
/// a sentence cut by the page end) is left out.
pub fn of_block(block: &str) -> Vec<String> {
    let text = unwrap(block);
    let mut out = Vec::new();
    let mut start = 0;
    let mut chars = text.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        if !matches!(c, '.' | '?' | '!') {
            continue;
        }
        let mut end = i + c.len_utf8();
        while let Some(&(j, q)) = chars.peek().filter(|(_, q)| matches!(q, '"' | '\u{201d}' | '\'' | '\u{2019}' | ')' | ']')) {
            end = j + q.len_utf8();
            chars.next();
        }
        let rest = &text[end..];
        let next = rest.trim_start().chars().next();
        let boundary = next.is_none() || (rest.starts_with(char::is_whitespace) && next.is_some_and(|n| !n.is_lowercase()));
        if boundary && !(c == '.' && next.is_some() && abbreviated(&text[start..i])) {
            out.push(text[start..end].trim().to_string());
            start = end;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::of_block;

    #[test]
    fn joins_lines_and_keeps_abbreviations_together() {
        let s = of_block("Smith et al. (2020) used 0.5 mg, e.g. in clini-\ncal trials. This is a state-of-\nthe-art \"test.\" Next one\nis cut");
        assert_eq!(s, ["Smith et al. (2020) used 0.5 mg, e.g. in clinical trials.", "This is a state-of-the-art \"test.\""]);
        assert!(of_block("5 Limitations and future research").is_empty());
        assert_eq!(of_block("Written by A. Rahman. Selesai!").len(), 2);
        assert!(of_block("").is_empty());
    }
}
