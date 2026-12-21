//! Readers of the print transcriptions under `references/` that the unit tests of several modules
//! share: the reader of their Markdown, the one of the integration tests, and the rows of the
//! tables that unit tests of more than one module take their printed values from.

use crate::analysis::{OperationKind, Sense};
use crate::basis::Coordinates;
use crate::math::{Matrix, Rational};

#[allow(dead_code)]
#[path = "../tests/common/markdown.rs"]
pub(crate) mod markdown;

use std::sync::OnceLock;

use markdown::{Document, Section, Table};

/// ITA 2016 Tables 1.4.2.1–1.4.2.5, pp. 52–53.
const SEITZ: &str = include_str!("../references/itc/vol-a-2016-tables-1.4.2-seitz.md");

/// ITA 2016 Table 1.5.1.1, pp. 77–80.
const TABLE_1_5_1_1: &str = include_str!("../references/itc/vol-a-2016-table-1.5.1.1.md");

/// ITA 2016 Chapter 2.2, the 17 plane groups, pp. 176–192.
const PLANE_GROUPS: &str = include_str!("../references/itc/vol-a-2016-plane-groups.md");

/// ITC Vol. E (2010) Part 2, the 7 frieze groups, pp. 32–38, and the tables of its Part 1 on them.
const FRIEZE_GROUPS: &str = include_str!("../references/itc/vol-e-2010-frieze-groups.md");

/// Litvin, _Magnetic Space Groups_ (2007), Table 3 - 1D: the 2 line groups.
const LINE_GROUPS: &str =
    include_str!("../references/litvin/magnetic-space-groups-2007-line-groups.md");

/// ITA 2016 Table 2.1.1.1, p. 143.
const TABLE_2_1_1_1: &str = include_str!("../references/itc/vol-a-table-2.1.1.1.md");

/// An entry of ITA 2016 Table 3.2.3.2 (pp. 745–769), a crystal class in one setting, with its
/// general position.
#[derive(Debug)]
pub(crate) struct GeneralPosition {
    /// The short symbol, as printed.
    pub(crate) short: String,
    /// The axes of the entry where the table prints them (`unique axis b`, `hexagonal axes`),
    /// else empty.
    pub(crate) axes: String,
    /// The coordinate triplets, in printed order, as the matrices whose rows are their components:
    /// the general position of a point group has no constant terms.
    pub(crate) triplets: Vec<Matrix<i64, 3>>,
}

impl GeneralPosition {
    /// The name of the entry in the transcription of the symmetry operations: the short symbol,
    /// with its axes after a comma where they are not the standard ones.
    pub(crate) fn name(&self) -> String {
        match self.axes.as_str() {
            "" | "hexagonal axes" => self.short.clone(),
            axes => format!("{}, {axes}", self.short),
        }
    }
}

/// A printed coordinate triplet without constant terms, such as `-x+y,-x,z`, read independently
/// of the crate: the matrix whose rows are its components.
pub(crate) fn triplet(s: &str) -> Matrix<i64, 3> {
    let rows: Vec<[i64; 3]> = s
        .split(',')
        .map(|component| {
            let mut row = [0; 3];
            let mut sign = 1;
            for c in component.chars() {
                match c {
                    '-' => sign = -1,
                    '+' => sign = 1,
                    'x' => (row[0], sign) = (row[0] + sign, 1),
                    'y' => (row[1], sign) = (row[1] + sign, 1),
                    'z' => (row[2], sign) = (row[2] + sign, 1),
                    _ => panic!("a triplet of x, y, z: {s}"),
                }
            }
            row
        })
        .collect();
    Matrix::new(rows.try_into().expect("three components"))
}

/// The general positions of the 32 crystal classes, ITA 2016 Table 3.2.3.2 (pp. 745–769), each
/// entry in printed order.
pub(crate) fn general_positions() -> Vec<GeneralPosition> {
    let mut tables = Document::parse(include_str!(
        "../references/itc/vol-a-table-3.2.3.2-general-positions.md"
    ))
    .tables()
    .unwrap();
    assert_eq!(tables.len(), 1, "one table of general positions");
    let table = tables.remove(0);
    let column = |name: &str| {
        table
            .column(name)
            .unwrap_or_else(|| panic!("no column {name}"))
    };
    let (short, axes, position) = (column("Short"), column("Axes"), column("General position"));
    let entries: Vec<GeneralPosition> = table
        .rows
        .iter()
        .map(|r| GeneralPosition {
            short: r[short].clone(),
            axes: r[axes].clone(),
            triplets: r[position].split_whitespace().map(triplet).collect(),
        })
        .collect();
    assert!(!entries.is_empty(), "no general positions");
    entries
}

/// The entry `name` (its heading up to ` — `) of the symmetry operations of the symmorphic space
/// groups with a primitive lattice, one entry for each setting of a crystal class, all through the
/// origin (ITA 2006, Part 7, `references/itc/vol-a-2006-symmetry-operations.md`).
pub(crate) fn symmetry_operations_entry(name: &str) -> Section<'static> {
    static DOCUMENT: OnceLock<Document> = OnceLock::new();
    let document = DOCUMENT.get_or_init(|| {
        Document::parse(include_str!(
            "../references/itc/vol-a-2006-symmetry-operations.md"
        ))
    });
    let heading = format!("{name} — ");
    document
        .sections()
        .into_iter()
        .find(|s| s.level == 2 && s.heading.starts_with(&heading))
        .unwrap_or_else(|| panic!("no entry {name}"))
}

/// ITA 2006 Part 7: the asymmetric units, positions and symmetry operations of Pnma, P4₂/mnm,
/// P6₃/mmc and Ia3̄d (pp. 298–299, 468–469, 600–601, 715–717), and the special positions of Pm3̄m
/// (p. 673).
pub(crate) fn space_group_operations() -> &'static Document {
    static DOCUMENT: OnceLock<Document> = OnceLock::new();
    DOCUMENT.get_or_init(|| {
        Document::parse(include_str!(
            "../references/itc/vol-a-2006-space-group-operations.md"
        ))
    })
}

/// The sections of that transcription that hold a group, those with a general position, in its
/// order: Pnma, P4₂/mnm, P6₃/mmc and Ia3̄d. The section of Pm3̄m holds its special positions only.
pub(crate) fn space_group_sections() -> Vec<Section<'static>> {
    let mut sections = space_group_operations().sections();
    sections.retain(|s| s.level == 2 && s.block("General position").is_some());
    assert_eq!(sections.len(), 4, "four space groups");
    sections
}

/// The one table under the heading `heading` of a transcription.
pub(crate) fn table(text: &str, heading: &str) -> Table {
    let doc = Document::parse(text);
    let section = doc
        .section(heading)
        .unwrap_or_else(|| panic!("no section {heading}"));
    let mut tables = section.tables().unwrap();
    assert_eq!(tables.len(), 1, "{heading}: one table");
    tables.remove(0)
}

/// The row of a table whose cell in the column `key` is `value`, the only one.
pub(crate) fn row<'a>(table: &'a Table, key: &str, value: &str) -> &'a [String] {
    let k = table
        .column(key)
        .unwrap_or_else(|| panic!("no column {key}"));
    let mut rows = table.rows.iter().filter(|r| r[k] == value);
    let found = rows
        .next()
        .unwrap_or_else(|| panic!("no row with {key} {value}"));
    assert!(rows.next().is_none(), "two rows with {key} {value}");
    found
}

/// A matrix printed by rows, rows separated by `;`, entries by spaces (`0 1/2 1/2; 1/2 0 1/2;
/// 1/2 1/2 0`).
pub(crate) fn printed_matrix<const N: usize>(text: &str) -> Matrix<Rational, N> {
    let rows: Vec<Vec<Rational>> = text
        .split(';')
        .map(|row| row.split_whitespace().map(|x| x.parse().unwrap()).collect())
        .collect();
    assert!(
        rows.len() == N && rows.iter().all(|r| r.len() == N),
        "{text}"
    );
    Matrix::new(std::array::from_fn(|i| std::array::from_fn(|j| rows[i][j])))
}

/// A row of ITA 2016 Tables 1.4.2.1–1.4.2.5 (pp. 52–53): the linear part of its coordinate
/// triplet (a doublet in the plane) and the parts of its Seitz symbol.
#[derive(Debug)]
pub(crate) struct Seitz<const N: usize> {
    /// The linear part of the printed triplet.
    pub(crate) linear: Matrix<i64, N>,
    /// The symbol without overbar, sense and subscript: `1`, `2`, `3`, `4`, `6` or `m`.
    pub(crate) symbol: String,
    /// Whether the symbol has an overbar.
    pub(crate) bar: bool,
    /// The printed sense, `+` or `-`.
    pub(crate) sense: Option<Sense>,
    /// The subscript: the axis of a rotation or rotoinversion, the normal of a reflection.
    pub(crate) direction: Option<[i64; N]>,
}

impl<const N: usize> Seitz<N> {
    /// The kind and n of the operation that the row prints, by its symbol: `1` the identity, `-1`
    /// the inversion, `m` a reflection, an n with an overbar a rotoinversion, otherwise a rotation.
    /// The n of a reflection, 2, is the crate's (its order); print writes `m` without one.
    pub(crate) fn kind(&self) -> (OperationKind, u8) {
        match (self.bar, self.symbol.as_str()) {
            (false, "1") => (OperationKind::Identity, 1),
            (true, "1") => (OperationKind::Inversion, 1),
            (false, "m") => (OperationKind::Reflection, 2),
            (true, n) => (OperationKind::Rotoinversion, n.parse().unwrap()),
            (false, n) => (OperationKind::Rotation, n.parse().unwrap()),
        }
    }
}

/// The row of the Table 1.4.2.`table` (`"1.4.2.1"` to `"1.4.2.5"`) whose coordinate triplet is
/// `triplet`, as printed.
pub(crate) fn seitz<const N: usize>(table: &str, triplet: &str) -> Seitz<N> {
    let rows = self::table(SEITZ, &format!("Table {table}"));
    let key = if N == 3 {
        "Coordinate triplet"
    } else {
        "Coordinate doublet"
    };
    let found = row(&rows, key, triplet);
    let printed = &found[rows.column("Seitz symbol").unwrap()];
    let (bar, rest) = match printed.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, printed.as_str()),
    };
    let (rest, direction) = match rest.split_once("_{") {
        Some((r, d)) => (r, Some(d.trim_end_matches('}'))),
        None => (rest, None),
    };
    let (symbol, sense) = match rest.split_once('^') {
        Some((s, "+")) => (s, Some(Sense::Plus)),
        Some((s, "-")) => (s, Some(Sense::Minus)),
        Some((_, other)) => panic!("no sense {other}"),
        None => (rest, None),
    };
    let coordinates: Coordinates<N> = triplet.parse().unwrap();
    Seitz {
        linear: coordinates.linear,
        symbol: symbol.to_string(),
        bar,
        sense,
        direction: direction.map(|d| {
            let mut components = Vec::new();
            let mut sign = 1;
            for c in d.chars() {
                if c == '-' {
                    sign = -1;
                } else {
                    components.push(sign * i64::from(c.to_digit(10).unwrap()));
                    sign = 1;
                }
            }
            components.try_into().unwrap()
        }),
    }
}

/// The printed P and Q = P⁻¹ of row `number` of ITA 2016 Table 1.5.1.1 (pp. 77–80).
pub(crate) fn table_1_5_1_1(number: usize) -> (Matrix<Rational, 3>, Matrix<Rational, 3>) {
    let tables = Document::parse(TABLE_1_5_1_1).tables().unwrap();
    let found = row(&tables[0], "No.", &number.to_string());
    (printed_matrix(&found[3]), printed_matrix(&found[4]))
}

/// A row of the positions of a printed group: multiplicity, Wyckoff letter, oriented site
/// symmetry and coordinates, in printed order.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct PrintedPosition {
    pub(crate) multiplicity: usize,
    pub(crate) letter: char,
    pub(crate) site: String,
    pub(crate) coordinates: Vec<String>,
}

/// A group of the plane as its page prints it: symbol, the fields of its head and its positions,
/// general position first.
#[derive(Debug)]
pub(crate) struct PrintedGroup {
    pub(crate) symbol: String,
    fields: Vec<(String, String)>,
    pub(crate) positions: Vec<PrintedPosition>,
}

impl PrintedGroup {
    /// The value of the field `name: value` of its head.
    pub(crate) fn field(&self, name: &str) -> Option<&str> {
        self.fields
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.as_str())
    }
}

/// A group as its section prints it, under a heading `number — symbol` (followed by `, p. N` where
/// the page is given): its symbol, the fields `name: value` of its head, and the rows of its table
/// of positions (the table with the column "Multiplicity"), its coordinates separated by
/// `separator`.
fn printed_group(s: &Section<'_>, separator: &str) -> PrintedGroup {
    let symbol = s.heading.split_once(" — ").unwrap().1;
    let symbol = symbol.split_once(',').map_or(symbol, |(symbol, _)| symbol);
    let fields = s
        .lines
        .iter()
        .filter(|l| !l.starts_with('|'))
        .filter_map(|l| l.split_once(": "))
        .map(|(n, v)| (n.to_string(), v.trim().to_string()))
        .collect();
    let mut tables = s.tables().unwrap();
    tables.retain(|t| t.column("Multiplicity").is_some());
    assert_eq!(tables.len(), 1, "{}: one table of positions", s.heading);
    let table = &tables[0];
    let column = |name: &str| table.column(name).unwrap();
    let positions = table
        .rows
        .iter()
        .map(|r| PrintedPosition {
            multiplicity: r[column("Multiplicity")].parse().unwrap(),
            letter: r[column("Letter")].chars().next().unwrap(),
            site: r[column("Site symmetry")].clone(),
            coordinates: r[column("Coordinates")]
                .split(separator)
                .map(str::to_string)
                .collect(),
        })
        .collect();
    PrintedGroup {
        symbol: symbol.to_string(),
        fields,
        positions,
    }
}

/// The groups of a transcription of one page per group, each under a heading `n — symbol, p. N`,
/// in the order of their numbers n from 1.
fn printed_groups(text: &str) -> Vec<PrintedGroup> {
    let doc = Document::parse(text);
    doc.sections()
        .iter()
        .filter(|s| s.level == 2 && s.heading.starts_with(|c: char| c.is_ascii_digit()))
        .enumerate()
        .map(|(k, s)| {
            let number = s.heading.split_once(" — ").unwrap().0;
            assert_eq!(number.parse::<usize>().unwrap(), k + 1, "{}", s.heading);
            printed_group(s, "; ")
        })
        .collect()
}

/// The 17 plane groups as ITA 2016 Chapter 2.2 prints them (pp. 176–192), in their order.
pub(crate) fn plane_groups() -> Vec<PrintedGroup> {
    let groups = printed_groups(PLANE_GROUPS);
    assert_eq!(groups.len(), 17);
    groups
}

/// The 7 frieze groups as ITC Vol. E (2010) Part 2 prints them (pp. 32–38), in their order.
pub(crate) fn frieze_groups() -> Vec<PrintedGroup> {
    let groups = printed_groups(FRIEZE_GROUPS);
    assert_eq!(groups.len(), 7);
    groups
}

/// The table of ITC Vol. E (2010) Part 1 on the frieze groups under the heading `heading`
/// (`"Table 1.2.1.3"`).
pub(crate) fn frieze_table(heading: &str) -> Table {
    table(FRIEZE_GROUPS, heading)
}

/// The 2 line groups as Litvin, _Magnetic Space Groups_ (2007), Table 3 - 1D prints them (pages
/// "TABLE 3 - 1D -1" and "-4"), each under a heading `number — symbol`, in their order: p1, pm.
pub(crate) fn line_groups() -> Vec<PrintedGroup> {
    let doc = Document::parse(LINE_GROUPS);
    let groups: Vec<PrintedGroup> = doc
        .sections()
        .iter()
        .filter(|s| s.level == 2 && s.heading.starts_with(|c: char| c.is_ascii_digit()))
        .map(|s| printed_group(s, ", "))
        .collect();
    assert_eq!(groups.len(), 2);
    groups
}

/// The block of ITA 2016 Table 2.1.1.1 (p. 143) of the dimension `n`: for space the first table
/// of the transcription, whose block has no heading of its own; for the plane and the line the
/// sections "Two dimensions" and "One dimension".
pub(crate) fn table_2_1_1_1(n: usize) -> Table {
    match n {
        3 => Document::parse(TABLE_2_1_1_1).tables().unwrap().remove(0),
        2 => table(TABLE_2_1_1_1, "Two dimensions"),
        1 => table(TABLE_2_1_1_1, "One dimension"),
        _ => panic!("no block of Table 2.1.1.1 in {n} dimensions"),
    }
}
