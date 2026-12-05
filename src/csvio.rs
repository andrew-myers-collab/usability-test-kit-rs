//! Read the SUS and task CSV files. Cells stay raw text; the checks judge them.

use std::fs;

/// Columns of the task file, in file order.
pub const TASK_COLS: [&str; 4] = ["participant", "task", "success", "time_s"];

/// One row of the SUS file. A blank answer is `None`.
#[derive(Debug, Clone, PartialEq)]
pub struct SusRow {
    pub line: usize,
    pub participant: String,
    pub answers: Vec<Option<String>>,
}

/// One row of the task file. Blank cells are `None`.
#[derive(Debug, Clone, PartialEq)]
pub struct TaskRow {
    pub line: usize,
    pub participant: String,
    pub task: String,
    pub success: Option<String>,
    pub time: Option<String>,
}

/// A file that cannot be read (Io) or has a wrong structure (Data). Both give exit code 2.
#[derive(Debug, Clone, PartialEq)]
pub enum LoadError {
    Io(String),
    Data(String),
}

impl LoadError {
    pub fn message(&self) -> String {
        match self {
            LoadError::Io(m) => m.clone(),
            LoadError::Data(m) => m.clone(),
        }
    }
}

/// participant, q1 .. q10
pub fn sus_columns() -> Vec<String> {
    let mut cols = vec!["participant".to_string()];
    for i in 1..=10 {
        cols.push(format!("q{}", i));
    }
    cols
}

/// Split CSV text into records. Each record has the physical line number of its last line.
/// A blank line gives an empty record. Quoted fields can hold commas, quotes ("") and line breaks.
pub fn parse_records(text: &str) -> Vec<(usize, Vec<String>)> {
    let chars: Vec<char> = text.chars().collect();
    let n = chars.len();
    let mut records: Vec<(usize, Vec<String>)> = Vec::new();
    let mut fields: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut in_quotes = false;
    let mut at_field_start = true;
    let mut has_content = false;
    let mut line = 0usize;
    let mut i = 0usize;
    while i < n {
        let c = chars[i];
        if c == '\r' || c == '\n' {
            let mut brk = String::new();
            brk.push(c);
            if c == '\r' && i + 1 < n && chars[i + 1] == '\n' {
                brk.push('\n');
                i += 1;
            }
            line += 1;
            if in_quotes {
                field.push_str(&brk);
            } else {
                if has_content {
                    fields.push(std::mem::take(&mut field));
                    records.push((line, std::mem::take(&mut fields)));
                } else {
                    records.push((line, Vec::new()));
                }
                field = String::new();
                fields = Vec::new();
                at_field_start = true;
                has_content = false;
            }
            i += 1;
            continue;
        }
        has_content = true;
        if in_quotes {
            if c == '"' {
                if i + 1 < n && chars[i + 1] == '"' {
                    field.push('"');
                    i += 1;
                } else {
                    in_quotes = false;
                }
            } else {
                field.push(c);
            }
        } else if c == ',' {
            fields.push(std::mem::take(&mut field));
            at_field_start = true;
        } else if c == '"' && at_field_start {
            in_quotes = true;
            at_field_start = false;
        } else {
            field.push(c);
            at_field_start = false;
        }
        i += 1;
    }
    if has_content {
        fields.push(field);
        records.push((line + 1, fields));
    }
    records
}

struct Table {
    names: Vec<String>,
    rows: Vec<(usize, Vec<String>)>,
}

impl Table {
    /// The trimmed cell of a named column, or None when it is blank or absent.
    /// When a name occurs twice, the last column wins.
    fn cell(&self, row: &[String], name: &str) -> Option<String> {
        let idx = self.names.iter().rposition(|n| n == name)?;
        let value = row.get(idx)?.trim().to_string();
        if value.is_empty() {
            None
        } else {
            Some(value)
        }
    }
}

fn read_table(path: &str, columns: &[String]) -> Result<Table, LoadError> {
    let bytes = fs::read(path).map_err(|e| LoadError::Io(format!("{}: {}", path, e)))?;
    let raw = String::from_utf8(bytes)
        .map_err(|_| LoadError::Data(format!("{}: the file is not valid UTF-8", path)))?;
    // Drop a byte order mark in front of the first header cell.
    let text = raw.strip_prefix('\u{feff}').unwrap_or(raw.as_str()).to_string();
    let mut records = parse_records(&text).into_iter();
    let header: Vec<String> = match records.next() {
        Some((_, h)) => h,
        None => Vec::new(),
    };
    let names: Vec<String> = header.iter().map(|h| h.trim().to_string()).collect();
    let missing: Vec<String> = columns
        .iter()
        .filter(|c| !names.iter().any(|n| n == *c))
        .cloned()
        .collect();
    if !missing.is_empty() {
        return Err(LoadError::Data(format!(
            "{}: missing column(s): {}",
            path,
            missing.join(", ")
        )));
    }
    let rows: Vec<(usize, Vec<String>)> = records.filter(|(_, r)| !r.is_empty()).collect();
    Ok(Table { names, rows })
}

/// Read a SUS file: `participant,q1..q10`.
pub fn read_sus(path: &str) -> Result<Vec<SusRow>, LoadError> {
    let cols = sus_columns();
    let table = read_table(path, &cols)?;
    let mut out = Vec::new();
    for (line, row) in table.rows.iter() {
        let answers: Vec<Option<String>> = cols[1..].iter().map(|c| table.cell(row, c)).collect();
        out.push(SusRow {
            line: *line,
            participant: table.cell(row, "participant").unwrap_or_default(),
            answers,
        });
    }
    Ok(out)
}

/// Read a task file: `participant,task,success,time_s`.
pub fn read_tasks(path: &str) -> Result<Vec<TaskRow>, LoadError> {
    let cols: Vec<String> = TASK_COLS.iter().map(|c| c.to_string()).collect();
    let table = read_table(path, &cols)?;
    let mut out = Vec::new();
    for (line, row) in table.rows.iter() {
        out.push(TaskRow {
            line: *line,
            participant: table.cell(row, "participant").unwrap_or_default(),
            task: table.cell(row, "task").unwrap_or_default(),
            success: table.cell(row, "success"),
            time: table.cell(row, "time_s"),
        });
    }
    Ok(out)
}
