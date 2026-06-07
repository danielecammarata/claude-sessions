use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct SessionMeta {
    pub name: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct ProjectMeta(pub HashMap<String, SessionMeta>);

fn meta_path(project_dir: &str) -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    PathBuf::from(home)
        .join(".claude/projects")
        .join(project_dir)
        .join("cs-meta.json")
}

pub fn load(project_dir: &str) -> ProjectMeta {
    let path = meta_path(project_dir);
    let Ok(content) = fs::read_to_string(&path) else {
        return ProjectMeta::default();
    };
    serde_json::from_str(&content).unwrap_or_default()
}

fn save(project_dir: &str, meta: &ProjectMeta) -> Result<()> {
    let path = meta_path(project_dir);
    let content = serde_json::to_string_pretty(meta)?;
    fs::write(path, content)?;
    Ok(())
}

pub fn get_name(project_dir: &str, session_id: &str) -> Option<String> {
    load(project_dir).0.get(session_id)?.name.clone()
}

pub fn set_name(project_dir: &str, session_id: &str, name: &str) -> Result<()> {
    let mut meta = load(project_dir);
    meta.0
        .entry(session_id.to_string())
        .or_default()
        .name = Some(name.to_string());
    save(project_dir, &meta)
}

pub fn remove(project_dir: &str, session_id: &str) -> Result<()> {
    let mut meta = load(project_dir);
    meta.0.remove(session_id);
    save(project_dir, &meta)
}
