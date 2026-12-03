//! A minimal table: first column left-aligned, the rest right-aligned
//! (they are numbers). No dependency, no colour.

pub struct Table {
    header: Vec<String>,
    rows: Vec<Vec<String>>,
}

impl Table {
    pub fn new(header: Vec<String>) -> Self {
        Self {
            header,
            rows: vec![],
        }
    }

    pub fn push(&mut self, row: Vec<String>) {
        assert_eq!(row.len(), self.header.len(), "row width must match header");
        self.rows.push(row);
    }

    fn widths(&self) -> Vec<usize> {
        (0..self.header.len())
            .map(|i| {
                std::iter::once(&self.header[i])
                    .chain(self.rows.iter().map(|r| &r[i]))
                    .map(|c| c.chars().count())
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
                if i == 0 {
                    format!("{c:<w$}")
                } else {
                    format!("{c:>w$}")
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
        let esc = |c: &String| c.replace('|', "\\|");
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
    fn escapes_pipes_in_markdown() {
        let mut t = Table::new(vec!["a".into()]);
        t.push(vec!["x|y".into()]);
        assert!(t.render_markdown().contains("x\\|y"));
    }
}
