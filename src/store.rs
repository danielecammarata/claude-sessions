use anyhow::{Context, Result};
use std::fs;
use std::path::PathBuf;

use crate::metadata;
use crate::session::{Session, Turn, load_turns, parse_session};

fn claude_dir() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    PathBuf::from(home).join(".claude")
}

fn projects_dir() -> PathBuf {
    claude_dir().join("projects")
}

fn active_session_ids() -> Vec<String> {
    let sessions_dir = claude_dir().join("sessions");
    let Ok(entries) = fs::read_dir(&sessions_dir) else {
        return vec![];
    };
    entries
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().map(|x| x == "json").unwrap_or(false))
        .filter_map(|e| {
            let content = fs::read_to_string(e.path()).ok()?;
            let v: serde_json::Value = serde_json::from_str(&content).ok()?;
            v.get("sessionId")?.as_str().map(|s| s.to_string())
        })
        .collect()
}

pub fn list_sessions() -> Result<Vec<Session>> {
    let active_ids = active_session_ids();
    let mut sessions = Vec::new();

    let entries = fs::read_dir(projects_dir()).context("reading ~/.claude/projects")?;
    for entry in entries.filter_map(|e| e.ok()) {
        let project_dir = entry.file_name().to_string_lossy().to_string();
        let project_path = entry.path();
        if !project_path.is_dir() {
            continue;
        }
        let files = fs::read_dir(&project_path).context("reading project dir")?;
        for file in files.filter_map(|e| e.ok()) {
            let path = file.path();
            if path.extension().map(|x| x == "jsonl").unwrap_or(false) {
                // skip subagent transcripts — they live inside a uuid subdir
                if path.parent().map(|p| p == project_path).unwrap_or(false) {
                    match parse_session(&path, &project_dir, &active_ids) {
                        Ok(mut session) => {
                            // apply custom name if set
                            if let Some(name) = metadata::get_name(&project_dir, &session.id) {
                                session.title = name;
                            }
                            sessions.push(session);
                        }
                        Err(_) => continue,
                    }
                }
            }
        }
    }

    sessions.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
    Ok(sessions)
}

pub fn find_session(id_prefix: &str) -> Result<Session> {
    let sessions = list_sessions()?;
    let matches: Vec<_> = sessions
        .into_iter()
        .filter(|s| s.id.starts_with(id_prefix))
        .collect();
    match matches.len() {
        0 => anyhow::bail!("no session found matching '{}'", id_prefix),
        1 => Ok(matches.into_iter().next().unwrap()),
        _ => anyhow::bail!("ambiguous prefix '{}' matches {} sessions", id_prefix, matches.len()),
    }
}

pub fn get_turns(session: &Session) -> Result<Vec<Turn>> {
    let path = projects_dir()
        .join(&session.project_dir)
        .join(format!("{}.jsonl", session.id));
    load_turns(&path)
}

pub fn delete_session(session: &Session) -> Result<()> {
    let project_path = projects_dir().join(&session.project_dir);
    let jsonl = project_path.join(format!("{}.jsonl", session.id));
    let subdir = project_path.join(&session.id);

    if jsonl.exists() {
        fs::remove_file(&jsonl)
            .with_context(|| format!("removing {}", jsonl.display()))?;
    }
    if subdir.exists() {
        fs::remove_dir_all(&subdir)
            .with_context(|| format!("removing {}", subdir.display()))?;
    }
    metadata::remove(&session.project_dir, &session.id).ok();
    Ok(())
}

pub fn rename_session(session: &Session, name: &str) -> Result<()> {
    metadata::set_name(&session.project_dir, &session.id, name)
}
