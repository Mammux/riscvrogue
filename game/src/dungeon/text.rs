//! Text wrapping and small prose helpers.

use super::*;

pub(super) fn wrap_message_text(text: &str, width: usize) -> Vec<alloc::string::String> {
    let mut lines: Vec<alloc::string::String> = Vec::new();
    let mut current = alloc::string::String::new();
    for word in text.split_whitespace() {
        if word.len() > width {
            if !current.is_empty() {
                lines.push(core::mem::take(&mut current));
            }
            let mut chunk = alloc::string::String::new();
            for ch in word.chars() {
                if chunk.len() + ch.len_utf8() > width {
                    lines.push(core::mem::take(&mut chunk));
                }
                chunk.push(ch);
            }
            if !chunk.is_empty() {
                lines.push(chunk);
            }
            continue;
        }
        if !current.is_empty() && current.len() + 1 + word.len() > width {
            lines.push(core::mem::take(&mut current));
        }
        if !current.is_empty() {
            current.push(' ');
        }
        current.push_str(word);
    }
    if !current.is_empty() {
        lines.push(current);
    }
    lines
}

pub(super) fn wrap_debug_text(text: &str, width: usize, out: &mut Vec<alloc::string::String>) {
    let mut line = alloc::string::String::new();
    for word in text.split(' ') {
        if !line.is_empty() && line.len() + 1 + word.len() > width {
            out.push(core::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    if !line.is_empty() {
        out.push(line);
    }
}

pub(super) fn join_prose_clauses(sentences: &[alloc::string::String]) -> alloc::string::String {
    let mut clauses: Vec<alloc::string::String> = Vec::new();
    for (index, sentence) in sentences.iter().enumerate() {
        let trimmed = sentence.trim_end_matches('.');
        if index == 0 {
            clauses.push(alloc::string::String::from(trimmed));
        } else {
            let lower = lowercase_first(trimmed);
            if let Some(rest) = lower.strip_prefix("it ") {
                clauses.push(alloc::string::String::from(rest));
            } else {
                clauses.push(lower);
            }
        }
    }
    let mut out = alloc::string::String::new();
    match clauses.len() {
        0 => {}
        1 => {
            out.push_str(&clauses[0]);
            out.push('.');
        }
        2 => {
            out.push_str(&clauses[0]);
            out.push_str(", and ");
            out.push_str(&clauses[1]);
            out.push('.');
        }
        _ => {
            for (index, clause) in clauses.iter().enumerate() {
                if index == 0 {
                    out.push_str(clause);
                } else if index + 1 == clauses.len() {
                    out.push_str(", and ");
                    out.push_str(clause);
                } else {
                    out.push_str(", ");
                    out.push_str(clause);
                }
            }
            out.push('.');
        }
    }
    out
}

pub(super) fn lowercase_first(text: &str) -> alloc::string::String {
    let mut out = alloc::string::String::from(text);
    if let Some(first) = out.as_bytes().first().copied() {
        if first.is_ascii_uppercase() {
            unsafe {
                out.as_bytes_mut()[0] = first.to_ascii_lowercase();
            }
        }
    }
    out
}

pub(super) fn join_prose_list(items: &[&str]) -> alloc::string::String {
    match items.len() {
        0 => alloc::string::String::new(),
        1 => alloc::string::String::from(items[0]),
        2 => alloc::format!("{} and {}", items[0], items[1]),
        _ => {
            let mut out = alloc::string::String::new();
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    if index + 1 == items.len() {
                        out.push_str(", and ");
                    } else {
                        out.push_str(", ");
                    }
                }
                out.push_str(item);
            }
            out
        }
    }
}

pub(super) fn capitalize(name: &str) -> alloc::string::String {
    let mut text = alloc::string::String::from(name);
    if let Some(first) = text.as_bytes().first().copied() {
        if first.is_ascii_lowercase() {
            unsafe {
                text.as_bytes_mut()[0] = first.to_ascii_uppercase();
            }
        }
    }
    text
}

/// Format non-negative counts compactly: 999, 1k (1000-1999), 2k, ...,
/// 1M (1,000,000-1,999,999), and so on through B, T, and E.
pub(crate) fn compact_count(value: u64) -> alloc::string::String {
    const UNITS: [(u64, &str); 5] = [
        (1_000_000_000_000_000_000, "E"),
        (1_000_000_000_000_000, "P"),
        (1_000_000_000_000, "T"),
        (1_000_000_000, "B"),
        (1_000_000, "M"),
    ];
    if value < 1000 {
        return alloc::format!("{}", value);
    }
    for &(divisor, suffix) in &UNITS {
        if value >= divisor {
            return alloc::format!("{}{}", value / divisor, suffix);
        }
    }
    alloc::format!("{}k", value / 1000)
}
