//! Minimal JSON helpers (no external crates).
use crate::nucleo::Item;

pub fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n")
}

fn field_str(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    // honour \" escapes minimally
    let mut out = String::new();
    let mut chars = rest.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                if let Some(n) = chars.next() {
                    out.push(n);
                }
            }
            '"' => return Some(out),
            _ => out.push(c),
        }
    }
    None
}

fn field_num(obj: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let mut end = 0;
    for (j, c) in rest.char_indices() {
        if c.is_ascii_digit() || c == '.' || c == '-' {
            end = j + c.len_utf8();
        } else {
            break;
        }
    }
    rest[..end].parse().ok()
}

/// Parse {"limit":6,"items":[{...}]} (also accepts a bare array).
/// Returns (items, limit).
pub fn parse_items(input: &str) -> Result<(Vec<Item>, usize), String> {
    let limit = field_num(input, "limit").map(|v| v as usize).filter(|v| *v > 0).unwrap_or(6);
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut start: Option<usize> = None;
    let mut in_str = false;
    let mut prev = '\0';
    for (i, c) in input.char_indices() {
        if c == '"' && prev != '\\' {
            in_str = !in_str;
        }
        if !in_str {
            match c {
                '{' => {
                    if depth == 1 {
                        start = Some(i);
                    }
                    depth += 1;
                }
                '}' => {
                    depth -= 1;
                    if depth == 1 {
                        if let Some(s) = start.take() {
                            let obj = &input[s..=i];
                            if let Some(title) = field_str(obj, "title") {
                                out.push(Item {
                                    title,
                                    url: field_str(obj, "url").ok_or("missing url")?,
                                    year: field_num(obj, "year").ok_or("missing year")? as i32,
                                    theme: field_str(obj, "theme").unwrap_or_else(|| "misc".into()),
                                    quality: field_num(obj, "quality").ok_or("missing quality")?,
                                    description: field_str(obj, "description").unwrap_or_default(),
                                });
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        prev = c;
    }
    if out.is_empty() {
        return Err("no items found".into());
    }
    Ok((out, limit))
}
