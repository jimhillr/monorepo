//! The tables a set of SQL files leaves behind, from the few statements that
//! change them: `CREATE`, `DROP` and `ALTER TABLE`, and `CREATE` and `DROP
//! INDEX`. Everything else is skipped. It reads text and runs nothing.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Column {
    pub name: String,
    /// The declared type's first word, empty when there is none.
    pub kind: String,
    /// The file that made it.
    pub file: String,
    /// In a primary key or a `UNIQUE`, or refers to another table.
    pub key: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Index {
    pub table: String,
    /// Every name after `ON table`: its columns, and what it filters by.
    pub names: Vec<String>,
}

/// One database after all its files.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Schema {
    pub tables: BTreeMap<String, Vec<Column>>,
    pub indexes: BTreeMap<String, Index>,
}

impl Schema {
    /// Runs one file's statements over the schema so far.
    pub fn apply(&mut self, file: &str, sql: &str) {
        for statement in statements(sql) {
            self.statement(file, &statement);
        }
    }

    fn statement(&mut self, file: &str, tokens: &[String]) {
        let mut t = Cursor(tokens);
        if t.eat(&["create"]) {
            // `TEMP`, `UNIQUE` and `VIRTUAL` change nothing here.
            let _ = t.eat(&["temp"])
                || t.eat(&["temporary"])
                || t.eat(&["unique"])
                || t.eat(&["virtual"]);
            if t.eat(&["table"]) {
                t.eat(&["if", "not", "exists"]);
                let name = t.name();
                if t.peek() == Some("(") && !self.tables.contains_key(&name) {
                    self.tables.insert(name, columns(file, t.0));
                }
            } else if t.eat(&["index"]) {
                t.eat(&["if", "not", "exists"]);
                let name = t.name();
                if t.eat(&["on"]) {
                    let table = t.name();
                    let names = t.0.to_vec();
                    self.indexes.entry(name).or_insert(Index { table, names });
                }
            }
        } else if t.eat(&["drop", "table"]) {
            t.eat(&["if", "exists"]);
            let name = t.name();
            self.tables.remove(&name);
            self.indexes.retain(|_, i| i.table != name);
        } else if t.eat(&["drop", "index"]) {
            t.eat(&["if", "exists"]);
            self.indexes.remove(&t.name());
        } else if t.eat(&["alter", "table"]) {
            let table = t.name();
            self.alter(file, &table, t);
        }
    }

    fn alter(&mut self, file: &str, table: &str, mut t: Cursor) {
        if t.eat(&["rename", "to"]) {
            let to = t.name();
            if let Some(columns) = self.tables.remove(table) {
                self.tables.insert(to.clone(), columns);
            }
            for index in self.indexes.values_mut().filter(|i| i.table == table) {
                index.table.clone_from(&to);
            }
            return;
        }
        let Some(columns) = self.tables.get_mut(table) else {
            return;
        };
        if t.eat(&["add"]) {
            t.eat(&["column"]);
            columns.extend(column(file, t.0));
        } else if t.eat(&["drop"]) {
            t.eat(&["column"]);
            let name = t.name();
            columns.retain(|c| c.name != name);
        } else if t.eat(&["rename"]) {
            t.eat(&["column"]);
            let from = t.name();
            t.eat(&["to"]);
            let to = t.name();
            for c in columns.iter_mut().filter(|c| c.name == from) {
                c.name.clone_from(&to);
                file.clone_into(&mut c.file);
            }
            let indexes = self.indexes.values_mut().filter(|i| i.table == table);
            for name in indexes.flat_map(|i| &mut i.names).filter(|n| **n == from) {
                name.clone_from(&to);
            }
        }
    }
}

/// The tokens of one statement still to read, all lowercase.
struct Cursor<'a>(&'a [String]);

impl<'a> Cursor<'a> {
    fn peek(&self) -> Option<&'a str> {
        self.0.first().map(String::as_str)
    }

    /// Skips `words` when they are all next.
    fn eat(&mut self, words: &[&str]) -> bool {
        let next = self.0.len() >= words.len() && self.0.iter().zip(words).all(|(a, b)| a == b);
        if next {
            self.0 = &self.0[words.len()..];
        }
        next
    }

    /// The next name, without its `main.` in front.
    fn name(&mut self) -> String {
        let mut name = String::new();
        while let Some((first, rest)) = self.0.split_first() {
            name.clone_from(first);
            self.0 = rest;
            if !self.eat(&["."]) {
                break;
            }
        }
        name
    }
}

/// The columns in a `CREATE TABLE`'s brackets, `tokens` starting at the
/// first one.
fn columns(file: &str, tokens: &[String]) -> Vec<Column> {
    let mut columns: Vec<Column> = Vec::new();
    for part in parts(tokens) {
        let first = part.first().map(String::as_str).unwrap_or_default();
        match first {
            "constraint" | "primary" | "unique" | "foreign" => {
                // Only the first brackets name this table's own columns.
                let names = part.iter().skip_while(|t| *t != "(");
                let names: Vec<&String> = names.take_while(|t| *t != ")").collect();
                for c in columns.iter_mut().filter(|c| names.contains(&&c.name)) {
                    c.key = true;
                }
            }
            "check" => {}
            _ => columns.extend(column(file, part)),
        }
    }
    columns
}

/// One column's definition.
fn column(file: &str, tokens: &[String]) -> Option<Column> {
    const AFTER_TYPE: [&str; 9] = [
        "primary",
        "not",
        "null",
        "unique",
        "check",
        "default",
        "collate",
        "references",
        "generated",
    ];
    let (name, rest) = tokens.split_first()?;
    let kind = rest
        .first()
        .filter(|k| !AFTER_TYPE.contains(&k.as_str()))
        .cloned()
        .unwrap_or_default();
    let key = rest
        .iter()
        .any(|t| matches!(t.as_str(), "primary" | "unique" | "references"));
    Some(Column {
        name: name.clone(),
        kind,
        file: file.to_string(),
        key,
    })
}

/// What the first brackets hold, split at their own commas.
fn parts(tokens: &[String]) -> Vec<&[String]> {
    let (mut out, mut depth, mut from) = (Vec::new(), 0_usize, 0_usize);
    for (i, token) in tokens.iter().enumerate() {
        match token.as_str() {
            "(" => {
                depth += 1;
                if depth == 1 {
                    from = i + 1;
                }
            }
            ")" => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    out.push(&tokens[from..i]);
                    return out;
                }
            }
            "," if depth == 1 => {
                out.push(&tokens[from..i]);
                from = i + 1;
            }
            _ => {}
        }
    }
    // The brackets never close, so this isn't a whole statement.
    Vec::new()
}

/// The statements in `sql`, each as its tokens. A trigger's body falls apart
/// into statements of its own, none of which changes a table.
fn statements(sql: &str) -> Vec<Vec<String>> {
    let mut out = vec![Vec::new()];
    let mut rest = sql;
    while let Some(c) = rest.chars().next() {
        if let Some(after) = rest.strip_prefix("--") {
            rest = after.split_once('\n').map_or("", |(_, r)| r);
            continue;
        }
        if let Some(after) = rest.strip_prefix("/*") {
            rest = after.split_once("*/").map_or("", |(_, r)| r);
            continue;
        }
        rest = &rest[c.len_utf8()..];
        let token = match c {
            _ if c.is_whitespace() => continue,
            ';' => {
                out.push(Vec::new());
                continue;
            }
            // Text, kept as a mark so it is never taken for a name.
            '\'' => {
                rest = rest.split_once('\'').map_or("", |(_, r)| r);
                "''".to_string()
            }
            '"' | '`' | '[' => {
                let end = if c == '[' { ']' } else { c };
                let (name, after) = rest.split_once(end).unwrap_or((rest, ""));
                rest = after;
                name.to_ascii_lowercase()
            }
            _ if in_name(c) => {
                let end = rest.find(|c: char| !in_name(c)).unwrap_or(rest.len());
                let (more, after) = rest.split_at(end);
                rest = after;
                format!("{c}{more}").to_ascii_lowercase()
            }
            _ => c.to_string(),
        };
        if let Some(statement) = out.last_mut() {
            statement.push(token);
        }
    }
    out.retain(|s| !s.is_empty());
    out
}

fn in_name(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || c == '$'
}

/// The `CREATE TABLE` statements written in a Rust file, ready for
/// [`Schema::apply`], without the file's own `#[cfg(test)] mod`. What a
/// format string fills in (`{t}_requests`, `{name}email TEXT`) is left out of
/// the name.
pub fn from_rust(text: &str) -> String {
    let text = text.replace("\r\n", "\n");
    let code = text
        .split_once("#[cfg(test)]\nmod ")
        .map_or(text.as_str(), |(code, _)| code);
    let mut plain = String::with_capacity(code.len());
    let mut chars = code.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' => match chars.next() {
                Some('n' | 't' | 'r') => plain.push('\n'),
                // A string carried on: Rust drops the break and the indent.
                Some('\n') => while chars.next_if(|c| c.is_whitespace()).is_some() {},
                Some(other) => plain.push(other),
                None => {}
            },
            _ => plain.push(c),
        }
    }
    let mut out = String::new();
    for (at, _) in plain.match_indices("CREATE TABLE") {
        if let Some(statement) = whole(&plain[at..]) {
            out.push_str(&without_fills(statement));
            out.push_str(";\n");
        }
    }
    out
}

/// A `CREATE TABLE` up to the bracket that closes it.
fn whole(text: &str) -> Option<&str> {
    let open = text.find('(')?;
    // Prose about `CREATE TABLE`, with a bracket somewhere later.
    if text[..open].split_whitespace().count() > 6 || text[..open].contains(['"', '`', ';']) {
        return None;
    }
    let mut depth = 0_usize;
    for (i, c) in text[open..].char_indices() {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            return Some(&text[..=open + i]);
        }
    }
    None
}

fn without_fills(text: &str) -> String {
    let (mut out, mut rest) = (String::new(), text);
    while let Some((before, after)) = rest.split_once('{') {
        out.push_str(before);
        rest = after.split_once('}').map_or("", |(_, r)| r);
    }
    out.push_str(rest);
    out
}
