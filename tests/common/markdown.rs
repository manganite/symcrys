//! The Markdown of the transcriptions in `references/`: a title, a head note with the source,
//! sections under headings, `name: value` fields, blocks of lines under a title line that ends
//! with `:`, and pipe tables with a header row and a separator row, in which `\|` is a literal
//! bar. Lines inside code fences (three backticks) are neither headings, block titles nor table
//! rows.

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

/// A block of a section: a title line that ends with `:` and the lines from the first line after
/// it that is not blank up to the next blank line or the end of the section.
pub struct Block<'a> {
    /// The title line without its `:`.
    pub title: &'a str,
    /// The lines of the block.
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

    /// The title: the text of the first line, which is a level-1 heading with text.
    pub fn title(&self) -> Option<&str> {
        let title = self.lines.first()?.strip_prefix("# ")?.trim();
        (!title.is_empty()).then_some(title)
    }

    /// The head note: the lines between the title and the first heading.
    pub fn head_note(&self) -> &[String] {
        let headings = self.headings();
        let end = headings.iter().map(|&(i, _)| i).find(|&i| i > 0);
        &self.lines[1.min(self.lines.len())..end.unwrap_or(self.lines.len())]
    }

    /// The source of the transcription, from its head note: the paragraph after `Source:`, or, for
    /// several sources, the list after `Sources:`, joined into one line.
    pub fn source(&self) -> Option<String> {
        let note = self.head_note();
        let (i, rest) = note.iter().enumerate().find_map(|(i, l)| {
            l.strip_prefix("Source:")
                .or_else(|| l.strip_prefix("Sources:"))
                .map(|rest| (i, rest.trim()))
        })?;
        let mut parts: Vec<&str> = Vec::new();
        if rest.is_empty() {
            parts.extend(
                note[i + 1..]
                    .iter()
                    .skip_while(|l| l.trim().is_empty())
                    .take_while(|l| l.starts_with("- ") || l.starts_with("  "))
                    .map(|l| l.trim()),
            );
        } else {
            parts.push(rest);
            parts.extend(
                note[i + 1..]
                    .iter()
                    .take_while(|l| !l.trim().is_empty())
                    .map(|l| l.trim()),
            );
        }
        (!parts.is_empty()).then(|| parts.join(" "))
    }

    /// The headings outside code fences: line index and level.
    fn headings(&self) -> Vec<(usize, usize)> {
        let code = in_code(&self.lines);
        self.lines
            .iter()
            .enumerate()
            .filter(|&(i, _)| !code[i])
            .filter_map(|(i, l)| heading_level(l).map(|level| (i, level)))
            .collect()
    }

    /// The sections, in order.
    pub fn sections(&self) -> Vec<Section<'_>> {
        let headings = self.headings();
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

    /// The first section whose heading is `name` or begins with `name` followed by a character
    /// that is not a letter or digit (`"Table 1"` names `Table 1: …` but not `Table 10`).
    pub fn section(&self, name: &str) -> Option<Section<'_>> {
        self.sections().into_iter().find(|s| {
            s.heading
                .strip_prefix(name)
                .is_some_and(|rest| !rest.starts_with(char::is_alphanumeric))
        })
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

    /// The blocks of the section, in order.
    pub fn blocks(&self) -> Vec<Block<'a>> {
        let lines = self.lines;
        let code = in_code(lines);
        let blank = |j: &usize| lines[*j].trim().is_empty();
        (0..lines.len())
            .filter(|&i| !code[i])
            .filter_map(|i| {
                let title = lines[i].trim_end().strip_suffix(':')?;
                let start = (i + 1..lines.len())
                    .find(|j| !blank(j))
                    .unwrap_or(lines.len());
                let end = (start..lines.len()).find(blank).unwrap_or(lines.len());
                Some(Block {
                    title,
                    lines: &lines[start..end],
                })
            })
            .collect()
    }

    /// The blocks whose title begins with `name`, in order.
    pub fn blocks_named(&self, name: &str) -> Vec<Block<'a>> {
        let mut blocks = self.blocks();
        blocks.retain(|b| b.title.starts_with(name));
        blocks
    }

    /// The first block whose title begins with `name`.
    pub fn block(&self, name: &str) -> Option<Block<'a>> {
        self.blocks_named(name).into_iter().next()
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

/// Which lines are inside a code fence, the fence lines included.
fn in_code(lines: &[String]) -> Vec<bool> {
    let mut inside = false;
    lines
        .iter()
        .map(|l| {
            if l.trim_start().starts_with("```") {
                inside = !inside;
                true
            } else {
                inside
            }
        })
        .collect()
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
    let code = in_code(lines);
    let is_row = |i: usize| !code[i] && lines[i].starts_with('|');
    let mut out = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        if !is_row(i) {
            i += 1;
            continue;
        }
        let start = i;
        while i < lines.len() && is_row(i) {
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
