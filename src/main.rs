mod cli;
mod metadata;
mod session;
mod store;
mod tui;

use anyhow::Result;
use clap::Parser;
use cli::{Cli, Command};
use std::io::{self, Write};

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        None => tui::run(),
        Some(Command::List) => cmd_list(),
        Some(Command::Show { id }) => cmd_show(&id),
        Some(Command::Rename { id, name }) => cmd_rename(&id, &name),
        Some(Command::Delete { id, yes }) => cmd_delete(&id, yes),
        Some(Command::Stats) => cmd_stats(),
    }
}

fn cmd_list() -> Result<()> {
    let sessions = store::list_sessions()?;
    if sessions.is_empty() {
        println!("No sessions found.");
        return Ok(());
    }

    let w_title = 40usize;
    let w_project = 32usize;

    println!(
        "  {:<8}  {:<w_title$}  {:<w_project$}  {:>4}  {}",
        "ID", "Title", "Project", "Msgs", "Updated",
    );
    println!("{}", "-".repeat(2 + 8 + 2 + w_title + 2 + w_project + 2 + 4 + 2 + 16));

    for s in &sessions {
        let active = if s.is_active { "• " } else { "  " };
        println!(
            "{}{:<8}  {:<w_title$}  {:<w_project$}  {:>4}  {}",
            active,
            &s.id[..6],
            truncate(&s.title, w_title),
            truncate(&s.project_path, w_project),
            s.message_count,
            s.updated_at.format("%Y-%m-%d %H:%M"),
        );
    }

    Ok(())
}

fn cmd_show(id: &str) -> Result<()> {
    let session = store::find_session(id)?;
    let turns = store::get_turns(&session)?;

    println!("Session: {}", session.id);
    println!("Title:   {}", session.title);
    println!("Project: {}", session.project_path);
    println!("Created: {}", session.created_at.format("%Y-%m-%d %H:%M UTC"));
    println!();

    for turn in &turns {
        let label = if turn.role == "user" { "You" } else { "Claude" };
        println!("[{}]", label);
        println!("{}", turn.content);
        println!();
    }

    Ok(())
}

fn cmd_rename(id: &str, name: &str) -> Result<()> {
    let session = store::find_session(id)?;
    store::rename_session(&session, name)?;
    println!("Renamed session {} to \"{}\"", &session.id[..8], name);
    Ok(())
}

fn cmd_delete(id: &str, yes: bool) -> Result<()> {
    let session = store::find_session(id)?;

    if !yes {
        print!(
            "Delete session \"{}\" ({})? [y/N] ",
            session.title,
            &session.id[..8]
        );
        io::stdout().flush()?;
        let mut input = String::new();
        io::stdin().read_line(&mut input)?;
        if !input.trim().eq_ignore_ascii_case("y") {
            println!("Aborted.");
            return Ok(());
        }
    }

    store::delete_session(&session)?;
    println!("Deleted session {}.", &session.id[..8]);
    Ok(())
}

fn cmd_stats() -> Result<()> {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    let path = std::path::PathBuf::from(home)
        .join(".claude")
        .join("stats-cache.json");

    let content = std::fs::read_to_string(&path)
        .map_err(|_| anyhow::anyhow!("~/.claude/stats-cache.json not found"))?;
    let v: serde_json::Value = serde_json::from_str(&content)?;

    println!("Total sessions:  {}", v["totalSessions"]);
    println!("Total messages:  {}", v["totalMessages"]);

    if let Some(activity) = v["dailyActivity"].as_array() {
        println!("\nLast 7 days:");
        for day in activity.iter().rev().take(7) {
            println!(
                "  {}  {} messages  {} sessions",
                day["date"].as_str().unwrap_or("?"),
                day["messageCount"],
                day["sessionCount"],
            );
        }
    }

    if let Some(models) = v["modelUsage"].as_object() {
        println!("\nModel usage:");
        for (model, stats) in models {
            let input = stats["inputTokens"].as_u64().unwrap_or(0);
            let output = stats["outputTokens"].as_u64().unwrap_or(0);
            println!("  {:<40} in: {:>8}  out: {:>8}", model, input, output);
        }
    }

    Ok(())
}

fn truncate(s: &str, max: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= max {
        format!("{:<max$}", s)
    } else {
        format!("{}…", chars[..max - 1].iter().collect::<String>())
    }
}
