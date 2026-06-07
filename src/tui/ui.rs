use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph, Wrap},
};

use crate::session::Turn;
use super::app::{App, Mode};

pub fn draw(f: &mut Frame, app: &App, turns: &[Turn]) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(35), Constraint::Percentage(65)])
        .split(f.area());

    draw_list(f, app, chunks[0]);
    draw_detail(f, app, turns, chunks[1]);
}

fn draw_list(f: &mut Frame, app: &App, area: Rect) {
    // Reserve bottom rows for filter/status/help
    let inner_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(3),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .split(area);

    let list_area = inner_chunks[0];
    let filter_area = inner_chunks[1];
    let help_area = inner_chunks[2];

    let visible_height = list_area.height.saturating_sub(2) as usize; // subtract borders

    let title = format!(" Sessions ({}) ", app.filtered.len());
    let items: Vec<ListItem> = app
        .filtered
        .iter()
        .skip(app.scroll_offset)
        .take(visible_height)
        .map(|&i| {
            let s = &app.sessions[i];
            let badge = if s.is_active { "[•] " } else { "    " };
            let label = format!(
                "{}{} — {}",
                badge,
                truncate(&s.title, 28),
                s.updated_at.format("%m/%d %H:%M")
            );
            let style = if s.is_active {
                Style::default().fg(Color::Green)
            } else {
                Style::default()
            };
            ListItem::new(label).style(style)
        })
        .collect();

    let mut state = ListState::default();
    let visual_selected = app.selected.saturating_sub(app.scroll_offset);
    state.select(Some(visual_selected));

    let list = List::new(items)
        .block(Block::default().borders(Borders::ALL).title(title))
        .highlight_style(
            Style::default()
                .bg(Color::DarkGray)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("> ");

    f.render_stateful_widget(list, list_area, &mut state);

    // Filter line
    let filter_text = match app.mode {
        Mode::Filter => format!("/ {}_", app.filter),
        _ if !app.filter.is_empty() => format!("/ {}", app.filter),
        _ => String::from(" / to filter"),
    };
    let filter_style = if app.mode == Mode::Filter {
        Style::default().fg(Color::Yellow)
    } else {
        Style::default().fg(Color::DarkGray)
    };
    f.render_widget(
        Paragraph::new(filter_text).style(filter_style),
        filter_area,
    );

    // Help bar
    let help = match &app.mode {
        Mode::Normal => " d:delete  r:rename  /:filter  q:quit",
        Mode::Filter => " Esc:cancel  Enter:confirm",
        Mode::Rename => " Enter:save  Esc:cancel",
        Mode::ConfirmDelete => " y:confirm  n/Esc:cancel",
    };
    f.render_widget(
        Paragraph::new(help).style(Style::default().fg(Color::DarkGray)),
        help_area,
    );
}

fn draw_detail(f: &mut Frame, app: &App, turns: &[Turn], area: Rect) {
    match &app.mode {
        Mode::Rename => {
            let block = Block::default().borders(Borders::ALL).title(" Rename ");
            let inner = block.inner(area);
            f.render_widget(block, area);
            let input = format!("New name: {}_", app.rename_input);
            f.render_widget(
                Paragraph::new(input).style(Style::default().fg(Color::Yellow)),
                inner,
            );
            return;
        }
        Mode::ConfirmDelete => {
            if let Some(s) = app.selected_session() {
                let block = Block::default().borders(Borders::ALL).title(" Confirm Delete ");
                let inner = block.inner(area);
                f.render_widget(block, area);
                let msg = format!(
                    "Delete session \"{}\"?\n\n[y] yes   [n/Esc] cancel",
                    s.title
                );
                f.render_widget(
                    Paragraph::new(msg).style(Style::default().fg(Color::Red)),
                    inner,
                );
                return;
            }
        }
        _ => {}
    }

    let Some(session) = app.selected_session() else {
        f.render_widget(
            Paragraph::new("No session selected")
                .block(Block::default().borders(Borders::ALL).title(" Detail ")),
            area,
        );
        return;
    };

    let title = format!(" {} ", truncate(&session.title, 40));
    let block = Block::default().borders(Borders::ALL).title(title);
    let inner = block.inner(area);
    f.render_widget(block, area);

    // Split detail: metadata header + conversation
    let detail_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(5), Constraint::Min(1)])
        .split(inner);

    // Metadata
    let status = if session.is_active { "active" } else { "idle" };
    let meta = vec![
        Line::from(vec![
            Span::styled("ID:      ", Style::default().fg(Color::DarkGray)),
            Span::raw(&session.id),
        ]),
        Line::from(vec![
            Span::styled("Project: ", Style::default().fg(Color::DarkGray)),
            Span::raw(truncate(&session.project_path, 55)),
        ]),
        Line::from(vec![
            Span::styled("Created: ", Style::default().fg(Color::DarkGray)),
            Span::raw(session.created_at.format("%Y-%m-%d %H:%M UTC").to_string()),
        ]),
        Line::from(vec![
            Span::styled("Messages:", Style::default().fg(Color::DarkGray)),
            Span::raw(format!(" {}   Status: {}", session.message_count, status)),
        ]),
    ];
    f.render_widget(Paragraph::new(meta), detail_chunks[0]);

    if let Some(msg) = &app.status_msg {
        // Overlay status message briefly — just show it in detail area
        let _ = msg; // rendered via turns below for simplicity
    }

    // Conversation turns
    let mut lines: Vec<Line> = Vec::new();
    for turn in turns {
        let role_style = if turn.role == "user" {
            Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)
        };
        let role_label = if turn.role == "user" { "You" } else { "Claude" };
        lines.push(Line::from(Span::styled(
            format!("[{}]", role_label),
            role_style,
        )));
        for content_line in turn.content.lines().take(8) {
            lines.push(Line::from(Span::raw(format!("  {}", content_line))));
        }
        if turn.content.lines().count() > 8 {
            lines.push(Line::from(Span::styled(
                "  ...",
                Style::default().fg(Color::DarkGray),
            )));
        }
        lines.push(Line::from(""));
    }

    let total_lines = lines.len();
    let visible = detail_chunks[1].height as usize;
    let max_scroll = total_lines.saturating_sub(visible);
    let scroll = app.detail_scroll.min(max_scroll) as u16;

    f.render_widget(
        Paragraph::new(lines)
            .wrap(Wrap { trim: false })
            .scroll((scroll, 0)),
        detail_chunks[1],
    );
}

fn truncate(s: &str, max: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= max {
        s.to_string()
    } else {
        format!("{}…", chars[..max - 1].iter().collect::<String>())
    }
}
