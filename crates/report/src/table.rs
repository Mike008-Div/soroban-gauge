//! A minimal table: first column left-aligned, the rest right-aligned
//! (they are numbers). No dependency, no colour.

pub struct Table {
    header: Vec<String>,
    rows: Vec<Vec<String>>,
}

/// Terminal columns `c` occupies: 0 for combining marks and zero-width
/// characters, 2 for East Asian wide/fullwidth characters and emoji, 1 for
/// everything else. A small table instead of a dependency; it covers the
/// ranges that show up in scenario names.
fn char_width(c: char) -> usize {
    let cp = c as u32;
    let zero = matches!(cp,
        0x0300..=0x036F | 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF | 0x20D0..=0x20FF
        | 0xFE00..=0xFE0F | 0xFE20..=0xFE2F | 0x200B..=0x200F | 0x2060..=0x2064);
    if zero {
        return 0;
    }
    let wide = matches!(cp,
        0x1100..=0x115F | 0x2E80..=0x303E | 0x3041..=0x33FF | 0x3400..=0x4DBF
        | 0x4E00..=0x9FFF | 0xA000..=0xA4CF | 0xAC00..=0xD7A3 | 0xF900..=0xFAFF
        | 0xFE30..=0xFE4F | 0xFF00..=0xFF60 | 0xFFE0..=0xFFE6
        | 0x1F300..=0x1F64F | 0x1F680..=0x1F6FF | 0x1F900..=0x1FAFF | 0x20000..=0x3FFFD);
    if wide {
        2
    } else {
        1
    }
}

/// Display width of `s` in terminal columns.
pub fn display_width(s: &str) -> usize {
    s.chars().map(char_width).sum()
}

/// `cell` with Markdown and HTML special characters escaped, so a scenario
/// name renders as text in a PR comment instead of as formatting or tags.
pub fn escape_markdown(cell: &str) -> String {
    let mut out = String::with_capacity(cell.len());
    for c in cell.chars() {
        match c {
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '&' => out.push_str("&amp;"),
            '\\' | '|' | '`' | '*' | '_' | '[' | ']' | '~' | '#' => {
                out.push('\\');
                out.push(c);
            }
            _ => out.push(c),
        }
    }
    out
}

/// `row` padded with empty cells or truncated to exactly `width` cells.
fn fit(mut row: Vec<String>, width: usize) -> Vec<String> {
    row.resize(width, String::new());
    row
}

impl Table {
    pub fn new(header: Vec<String>) -> Self {
        Self {
            header,
            rows: vec![],
        }
    }

    /// Adds a row. A row with the wrong number of cells is a caller bug:
    /// debug builds (and tests) panic on it, release builds pad with empty
    /// cells or drop the extra ones rather than crash in a user's terminal.
    pub fn push(&mut self, row: Vec<String>) {
        debug_assert_eq!(row.len(), self.header.len(), "row width must match header");
        self.rows.push(fit(row, self.header.len()));
    }

    fn widths(&self) -> Vec<usize> {
        (0..self.header.len())
            .map(|i| {
                std::iter::once(&self.header[i])
                    .chain(self.rows.iter().map(|r| &r[i]))
                    .map(|c| display_width(c))
                    .max()
                    .unwrap_or(0)
            })
            .collect()
    }

    fn line(cells: &[String], widths: &[usize], sep: &str) -> String {
        cells
            .iter()
            .zip(widths)
            .enumerate()
            .map(|(i, (c, w))| {
                // `format!` pads by char count, which is wrong for wide
                // characters, so pad by display width by hand.
                let pad = " ".repeat(w.saturating_sub(display_width(c)));
                if i == 0 {
                    format!("{c}{pad}")
                } else {
                    format!("{pad}{c}")
                }
            })
            .collect::<Vec<_>>()
            .join(sep)
    }

    pub fn render_plain(&self) -> String {
        let w = self.widths();
        let mut out = Self::line(&self.header, &w, "  ").trim_end().to_string();
        out.push('\n');
        for r in &self.rows {
            out.push_str(Self::line(r, &w, "  ").trim_end());
            out.push('\n');
        }
        out
    }

    pub fn render_markdown(&self) -> String {
        let esc = |c: &String| escape_markdown(c);
        let mut out = format!(
            "| {} |\n",
            self.header.iter().map(esc).collect::<Vec<_>>().join(" | ")
        );
        out.push_str(&format!(
            "|{}|\n",
            (0..self.header.len())
                .map(|i| if i == 0 { "---" } else { "---:" })
                .collect::<Vec<_>>()
                .join("|")
        ));
        for r in &self.rows {
            out.push_str(&format!(
                "| {} |\n",
                r.iter().map(esc).collect::<Vec<_>>().join(" | ")
            ));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aligns_columns() {
        let mut t = Table::new(vec!["name".into(), "n".into()]);
        t.push(vec!["a".into(), "1,000".into()]);
        t.push(vec!["longer".into(), "5".into()]);
        assert_eq!(
            t.render_plain(),
            "name        n\na       1,000\nlonger      5\n"
        );
    }

    #[test]
    fn measures_display_width() {
        assert_eq!(display_width("abc"), 3);
        assert_eq!(display_width("测试"), 4);
        assert_eq!(display_width("🚀"), 2);
        assert_eq!(display_width("e\u{301}"), 1); // e + combining acute
    }

    #[test]
    fn wide_names_keep_columns_aligned() {
        let mut t = Table::new(vec!["name".into(), "n".into()]);
        t.push(vec!["测试".into(), "1".into()]);
        t.push(vec!["🚀 go".into(), "22".into()]);
        t.push(vec!["plain".into(), "333".into()]);
        let out = t.render_plain();
        let widths: Vec<usize> = out.lines().map(display_width).collect();
        assert!(widths.iter().all(|w| *w == widths[0]), "{out}\n{widths:?}");
    }

    #[test]
    fn fit_pads_and_truncates() {
        assert_eq!(fit(vec!["a".into()], 3), vec!["a", "", ""]);
        assert_eq!(
            fit(vec!["a".into(), "b".into(), "c".into()], 2),
            vec!["a", "b"]
        );
    }

    #[test]
    #[cfg(debug_assertions)]
    #[should_panic(expected = "row width must match header")]
    fn wrong_width_panics_in_debug_builds() {
        Table::new(vec!["a".into(), "b".into()]).push(vec!["x".into()]);
    }

    #[test]
    fn escapes_markdown_and_html() {
        assert_eq!(escape_markdown("<b>*x*</b>"), r"&lt;b&gt;\*x\*&lt;/b&gt;");
        assert_eq!(escape_markdown("a_b `c` [d]"), r"a\_b \`c\` \[d\]");
        assert_eq!(escape_markdown("1,204,331"), "1,204,331");
        let mut t = Table::new(vec!["name".into()]);
        t.push(vec!["<script>".into()]);
        assert!(!t.render_markdown().contains("<script>"));
    }

    #[test]
    fn escapes_pipes_in_markdown() {
        let mut t = Table::new(vec!["a".into()]);
        t.push(vec!["x|y".into()]);
        assert!(t.render_markdown().contains("x\\|y"));
    }
}
