//! The Markdown of the transcriptions in `references/`: a title, a head note with the source,
//! sections under headings, `name: value` fields, and pipe tables with a header row and a separator
//! row, in which `\|` is a literal bar.

/// A transcription: its lines, with the headings indexed.
pub struct Document {
    lines: Vec<String>,
}

/// The lines under one heading, up to the next heading of the same or a higher level.
pub struct Section<'a> {
    /// The heading without its `#` marks.
    pub heading: &'a str,
    /// The number of `#` marks.
    pub level: usize,
    /// The lines after the heading.
    pub lines: &'a [String],
}

/// A pipe table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Table {
    /// The cells of the header row.
    pub header: Vec<String>,
    /// The cells of the rows below the separator row.
    pub rows: Vec<Vec<String>>,
}

impl Document {
    /// Parses a transcription.
    pub fn parse(text: &str) -> Self {
        Self {
            lines: text.lines().map(str::to_string).collect(),
        }
    }

    /// The title: the text of the first line, which is a level-1 heading.
    pub fn title(&self) -> Option<&str> {
        self.lines.first()?.strip_prefix("# ")
    }

    /// The source of the transcription: the text after the first `Source:` of the head note, or,
    /// for several sources, the list items after `Sources:`.
    pub fn source(&self) -> Option<String> {
        let (i, rest) = self.lines.iter().enumerate().find_map(|(i, l)| {
            l.strip_prefix("Source:")
                .or_else(|| l.strip_prefix("Sources:"))
                .map(|rest| (i, rest.trim()))
        })?;
        if !rest.is_empty() {
            return Some(rest.to_string());
        }
        let items: Vec<&str> = self.lines[i + 1..]
            .iter()
            .skip_while(|l| l.trim().is_empty())
            .take_while(|l| l.starts_with("- ") || l.starts_with("  "))
            .map(|l| l.trim())
            .collect();
        (!items.is_empty()).then(|| items.join(" "))
    }

    /// The sections, in order.
    pub fn sections(&self) -> Vec<Section<'_>> {
        let headings: Vec<(usize, usize)> = self
            .lines
            .iter()
            .enumerate()
            .filter_map(|(i, l)| heading_level(l).map(|level| (i, level)))
            .collect();
        headings
            .iter()
            .enumerate()
            .map(|(k, &(i, level))| {
                let end = headings[k + 1..]
                    .iter()
                    .find(|&&(_, other)| other <= level)
                    .map_or(self.lines.len(), |&(j, _)| j);
                Section {
                    heading: self.lines[i][level..].trim(),
                    level,
                    lines: &self.lines[i + 1..end],
                }
            })
            .collect()
    }

    /// The first section whose heading starts with `prefix`.
    pub fn section(&self, prefix: &str) -> Option<Section<'_>> {
        self.sections()
            .into_iter()
            .find(|s| s.heading.starts_with(prefix))
    }

    /// Every table of the document, in order.
    pub fn tables(&self) -> Result<Vec<Table>, String> {
        tables(&self.lines)
    }
}

impl<'a> Section<'a> {
    /// The value of the field `name: value` of the section.
    pub fn field(&self, name: &str) -> Option<&'a str> {
        self.lines.iter().find_map(|l| {
            l.strip_prefix(name)
                .and_then(|rest| rest.strip_prefix(':'))
                .map(str::trim)
        })
    }

    /// The tables of the section, in order.
    pub fn tables(&self) -> Result<Vec<Table>, String> {
        tables(self.lines)
    }
}

impl Table {
    /// The index of the column with the given header.
    pub fn column(&self, header: &str) -> Option<usize> {
        self.header.iter().position(|h| h == header)
    }

    /// The cells of one column, by its header.
    pub fn column_cells(&self, header: &str) -> Option<Vec<&str>> {
        let c = self.column(header)?;
        Some(self.rows.iter().map(|r| r[c].as_str()).collect())
    }
}

fn heading_level(line: &str) -> Option<usize> {
    let level = line.bytes().take_while(|&b| b == b'#').count();
    (level > 0 && line[level..].starts_with(' ')).then_some(level)
}

/// The cells of one table row: the text between unescaped bars, trimmed, with `\|` read as `|`.
pub fn split_row(line: &str) -> Vec<String> {
    let inner = line.trim();
    let inner = inner.strip_prefix('|').unwrap_or(inner);
    let inner = inner.strip_suffix('|').unwrap_or(inner);
    let mut cells = Vec::new();
    let mut cell = String::new();
    let mut chars = inner.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' if chars.peek() == Some(&'|') => {
                cell.push('|');
                chars.next();
            }
            '|' => cells.push(std::mem::take(&mut cell).trim().to_string()),
            _ => cell.push(c),
        }
    }
    cells.push(cell.trim().to_string());
    cells
}

/// Writes one table row, escaping bars in the cells; `split_row` reads it back.
pub fn join_row(cells: &[String]) -> String {
    let escaped: Vec<String> = cells.iter().map(|c| c.replace('|', "\\|")).collect();
    format!("| {} |", escaped.join(" | "))
}

fn is_separator(line: &str) -> bool {
    let cells = split_row(line);
    !cells.is_empty()
        && cells.iter().all(|c| {
            let c = c.strip_prefix(':').unwrap_or(c);
            let c = c.strip_suffix(':').unwrap_or(c);
            !c.is_empty() && c.bytes().all(|b| b == b'-')
        })
}

/// The pipe tables among `lines`: each a run of lines starting with `|`, of which the first is the
/// header and the second the separator. A table without a separator, or with a row of another width
/// than its header, is an error that names the line.
pub fn tables(lines: &[String]) -> Result<Vec<Table>, String> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        if !lines[i].starts_with('|') {
            i += 1;
            continue;
        }
        let start = i;
        while i < lines.len() && lines[i].starts_with('|') {
            i += 1;
        }
        let block = &lines[start..i];
        if block.len() < 2 || !is_separator(&block[1]) {
            return Err(format!(
                "line {}: a table without a separator row",
                start + 1
            ));
        }
        let header = split_row(&block[0]);
        if split_row(&block[1]).len() != header.len() {
            return Err(format!(
                "line {}: the separator row has another width",
                start + 2
            ));
        }
        let mut rows = Vec::with_capacity(block.len() - 2);
        for (k, line) in block[2..].iter().enumerate() {
            let row = split_row(line);
            if row.len() != header.len() {
                return Err(format!(
                    "line {}: {} cells under a header of {}",
                    start + 3 + k,
                    row.len(),
                    header.len()
                ));
            }
            rows.push(row);
        }
        out.push(Table { header, rows });
    }
    Ok(out)
}
