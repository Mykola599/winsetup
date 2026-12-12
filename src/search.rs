//! Search for programs that are not in the built-in list, using `winget search`.
use crate::sys;

#[derive(Clone, Debug)]
pub struct Hit {
    pub name: String,
    pub id: String,
    pub version: String,
}

#[derive(Default)]
pub struct SearchState {
    pub loading: bool,
    pub query: String,
    pub hits: Vec<Hit>,
    pub error: Option<String>,
    pub done: bool,
}

pub fn clean_query(q: &str) -> String {
    q.chars()
        .filter(|c| c.is_alphanumeric() || matches!(c, ' ' | '.' | '-' | '_' | '+'))
        .take(60)
        .collect::<String>()
        .trim()
        .to_string()
}

pub fn search(q: &str) -> Result<Vec<Hit>, String> {
    let q = clean_query(q);
    if q.is_empty() {
        return Ok(vec![]);
    }
    let out = sys::hidden("winget")
        .args(["search", &q, "--accept-source-agreements", "--disable-interactivity"])
        .output()
        .map_err(|e| e.to_string())?;
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    Ok(parse(&text))
}

/// Parses winget's text table by column offsets taken from the header line
/// (works for any UI language of Windows).
fn parse(text: &str) -> Vec<Hit> {
    let lines: Vec<&str> = text.lines().map(|l| l.rsplit('\r').next().unwrap_or(l)).collect();
    let Some(sep) = lines.iter().position(|l| {
        let t = l.trim();
        t.len() > 10 && t.chars().all(|c| c == '-')
    }) else {
        return vec![];
    };
    if sep == 0 {
        return vec![];
    }
    let header: Vec<char> = lines[sep - 1].chars().collect();
    let mut offs: Vec<usize> = Vec::new();
    for i in 0..header.len() {
        let starts = !header[i].is_whitespace()
            && (i == 0 || (header[i - 1].is_whitespace() && (i < 2 || header[i - 2].is_whitespace())));
        if starts {
            offs.push(i);
        }
    }
    if offs.len() < 2 {
        return vec![];
    }
    let slice = |chars: &[char], a: usize, b: Option<usize>| -> String {
        let end = b.unwrap_or(chars.len()).min(chars.len());
        if a >= end { String::new() } else { chars[a..end].iter().collect::<String>().trim().to_string() }
    };
    let mut hits = Vec::new();
    for l in &lines[sep + 1..] {
        let chars: Vec<char> = l.chars().collect();
        let name = slice(&chars, offs[0], Some(offs[1]));
        let id = slice(&chars, offs[1], offs.get(2).copied());
        let version = if offs.len() > 2 { slice(&chars, offs[2], offs.get(3).copied()) } else { String::new() };
        if !id.is_empty() && !id.contains(' ') && !name.is_empty() {
            hits.push(Hit { name, id, version });
        }
        if hits.len() >= 30 {
            break;
        }
    }
    hits
}
