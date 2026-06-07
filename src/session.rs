use anyhow::Result;
use chrono::{DateTime, Utc};
use serde_json::Value;
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::Path;

#[derive(Debug, Clone)]
pub struct Session {
    pub id: String,
    pub project_path: String,
    pub project_dir: String,
    pub title: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub message_count: usize,
    pub is_active: bool,
}

pub fn parse_session(jsonl_path: &Path, project_dir: &str, active_ids: &[String]) -> Result<Session> {
    let file = fs::File::open(jsonl_path)?;
    let reader = BufReader::new(file);

    let id = jsonl_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_string();

    let mut title: Option<String> = None;
    let mut slug: Option<String> = None;
    let mut cwd: Option<String> = None;
    let mut created_at: Option<DateTime<Utc>> = None;
    let mut updated_at: Option<DateTime<Utc>> = None;
    let mut message_count = 0usize;

    for line in reader.lines() {
        let line = line?;
        let v: Value = match serde_json::from_str(&line) {
            Ok(v) => v,
            Err(_) => continue,
        };

        let event_type = v.get("type").and_then(|t| t.as_str()).unwrap_or("");

        // Timestamps — try ISO string first, then integer ms
        let ts = v.get("timestamp").and_then(|t| {
            if let Some(s) = t.as_str() {
                s.parse::<DateTime<Utc>>().ok()
            } else if let Some(ms) = t.as_i64() {
                DateTime::from_timestamp_millis(ms)
            } else {
                None
            }
        });

        if let Some(ts) = ts {
            if created_at.is_none() {
                created_at = Some(ts);
            }
            updated_at = Some(ts);
        }

        match event_type {
            "user" => {
                message_count += 1;
                if slug.is_none() {
                    slug = v.get("slug").and_then(|s| s.as_str()).map(|s| s.to_string());
                }
                // Extract the real path from the first user message
                if cwd.is_none() {
                    cwd = v.get("cwd").and_then(|c| c.as_str()).map(|s| s.to_string());
                }
            }
            "assistant" => {
                message_count += 1;
            }
            "ai-title" => {
                if title.is_none() {
                    title = v.get("title").and_then(|t| t.as_str()).map(|s| s.to_string());
                }
            }
            _ => {}
        }
    }

    let resolved_title = title
        .or(slug)
        .unwrap_or_else(|| id[..8.min(id.len())].to_string());

    // Use cwd from JSONL as the canonical project path; fall back to a
    // tilde-prefixed version of the dir name if not found
    let home = std::env::var("HOME").unwrap_or_default();
    let project_path = cwd.unwrap_or_else(|| {
        let stripped = project_dir.strip_prefix('-').unwrap_or(project_dir);
        format!("/{}", stripped)
    });
    let display_path = if !home.is_empty() && project_path.starts_with(&home) {
        format!("~{}", &project_path[home.len()..])
    } else {
        project_path
    };

    Ok(Session {
        is_active: active_ids.contains(&id),
        project_path: display_path,
        project_dir: project_dir.to_string(),
        created_at: created_at.unwrap_or_else(Utc::now),
        updated_at: updated_at.unwrap_or_else(Utc::now),
        title: resolved_title,
        message_count,
        id,
    })
}

#[derive(Debug)]
pub struct Turn {
    pub role: String,
    pub content: String,
}

pub fn load_turns(jsonl_path: &Path) -> Result<Vec<Turn>> {
    let file = fs::File::open(jsonl_path)?;
    let reader = BufReader::new(file);
    let mut turns = Vec::new();

    for line in reader.lines() {
        let line = line?;
        let v: Value = match serde_json::from_str(&line) {
            Ok(v) => v,
            Err(_) => continue,
        };

        let event_type = v.get("type").and_then(|t| t.as_str()).unwrap_or("");
        if event_type != "user" && event_type != "assistant" {
            continue;
        }

        let role = event_type.to_string();
        let content = extract_content(&v);
        if !content.is_empty() {
            turns.push(Turn { role, content });
        }
    }

    Ok(turns)
}

fn extract_content(v: &Value) -> String {
    let msg = match v.get("message") {
        Some(m) => m,
        None => return String::new(),
    };

    // content can be a string or an array of blocks
    match msg.get("content") {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Array(blocks)) => blocks
            .iter()
            .filter_map(|b| {
                if b.get("type").and_then(|t| t.as_str()) == Some("text") {
                    b.get("text").and_then(|t| t.as_str()).map(|s| s.to_string())
                } else {
                    None
                }
            })
            .collect::<Vec<_>>()
            .join("\n"),
        _ => String::new(),
    }
}
