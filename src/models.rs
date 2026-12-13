#[derive(Clone, Copy, Debug)]
pub struct Quiz {
    pub question: &'static str,
    pub options: &'static [&'static str],
    pub correct_index: usize,
    pub explanation: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub struct QaItem {
    pub question: &'static str,
    pub answer: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub struct SyntaxItem {
    pub token: &'static str,
    pub meaning: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub struct Lesson {
    pub id: &'static str,
    pub number: usize,
    pub track_number: usize,
    pub track_title: &'static str,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub level: &'static str,
    pub estimated_minutes: usize,
    pub theory_html: &'static str,
    pub syntax_xray: &'static [SyntaxItem],
    pub tips: &'static [&'static str],
    pub qa: &'static [QaItem],
    pub quiz: Quiz,
    pub exercise_prompt_html: &'static str,
    pub starter_code: &'static str,
    pub test_harness: &'static str,
    pub expected_stdout: &'static [&'static str],
    pub required_patterns: &'static [&'static str],
    pub forbidden_patterns: &'static [&'static str],
    pub hints: &'static [&'static str],
    pub solution_code: &'static str,
    pub solution_explanation: &'static str,
    pub related_project_id: Option<&'static str>,
}

#[derive(Clone, Copy, Debug)]
pub struct CrateEntry {
    pub name: &'static str,
    pub category: &'static str,
    pub tagline: &'static str,
    pub cargo_add_cmd: &'static str,
    pub why_use_it: &'static str,
    pub example_code: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub struct ProjectFile {
    pub relative_path: &'static str,
    pub content: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub struct ProjectTemplate {
    pub id: &'static str,
    pub title: &'static str,
    pub category: &'static str,
    pub difficulty: &'static str,
    pub crates_used: &'static [&'static str],
    pub description: &'static str,
    pub how_to_run: &'static str,
    pub files: &'static [ProjectFile],
}

#[derive(Clone, Copy, Debug)]
pub struct FaqEntry {
    pub id: &'static str,
    pub category: &'static str,
    pub error_code: &'static str,
    pub question: &'static str,
    pub answer_html: &'static str,
    pub bad_example: &'static str,
    pub good_example: &'static str,
}

pub fn json_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 16);
    out.push('"');
    for ch in input.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0C}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

pub fn json_str_array(items: &[&str]) -> String {
    let mut out = String::from("[");
    for (idx, item) in items.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        out.push_str(&json_escape(item));
    }
    out.push(']');
    out
}

/// Extrai um campo string simples `"key": "value"` de um payload JSON plano.
pub fn extract_json_string(json: &str, key: &str) -> Option<String> {
    let pattern = format!("\"{}\"", key);
    let mut search_from = 0;
    while let Some(rel_pos) = json[search_from..].find(&pattern) {
        let key_pos = search_from + rel_pos;
        let after_key = &json[key_pos + pattern.len()..];
        let trimmed = after_key.trim_start();
        if let Some(after_colon) = trimmed.strip_prefix(':') {
            let val_trimmed = after_colon.trim_start();
            if let Some(after_quote) = val_trimmed.strip_prefix('"') {
                let mut result = String::new();
                let mut chars = after_quote.chars();
                while let Some(c) = chars.next() {
                    if c == '"' {
                        return Some(result);
                    } else if c == '\\' {
                        match chars.next()? {
                            '"' => result.push('"'),
                            '\\' => result.push('\\'),
                            '/' => result.push('/'),
                            'n' => result.push('\n'),
                            'r' => result.push('\r'),
                            't' => result.push('\t'),
                            'b' => result.push('\u{08}'),
                            'f' => result.push('\u{0C}'),
                            'u' => {
                                let mut hex = String::with_capacity(4);
                                for _ in 0..4 {
                                    hex.push(chars.next()?);
                                }
                                if let Ok(code) = u32::from_str_radix(&hex, 16) {
                                    if let Some(decoded) = char::from_u32(code) {
                                        result.push(decoded);
                                    }
                                }
                            }
                            other => result.push(other),
                        }
                    } else {
                        result.push(c);
                    }
                }
                return None;
            }
        }
        search_from = key_pos + pattern.len();
    }
    None
}
