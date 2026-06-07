use anyhow::Result;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyModifiers},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{Terminal, backend::CrosstermBackend};
use std::io;
use std::time::Duration;

mod app;
mod ui;

use app::{App, Mode};
use crate::session::Turn;
use crate::store;

pub fn run() -> Result<()> {
    let sessions = store::list_sessions()?;

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new(sessions);
    let mut turns: Vec<Turn> = Vec::new();
    refresh_turns(&app, &mut turns);

    let res = run_loop(&mut terminal, &mut app, &mut turns);

    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    res
}

fn refresh_turns(app: &App, turns: &mut Vec<Turn>) {
    *turns = app
        .selected_session()
        .and_then(|s| store::get_turns(s).ok())
        .unwrap_or_default();
}

fn run_loop(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    app: &mut App,
    turns: &mut Vec<Turn>,
) -> Result<()> {


    loop {
        let height = terminal.size().map(|s| s.height as usize).unwrap_or(24);
        let list_visible = height.saturating_sub(4); // borders + filter + help

        terminal.draw(|f| ui::draw(f, app, turns))?;

        if !event::poll(Duration::from_millis(200))? {
            continue;
        }

        let Event::Key(key) = event::read()? else {
            continue;
        };

        // Clear one-shot status message on any key
        app.status_msg = None;

        match app.mode {
            Mode::Normal => match key.code {
                KeyCode::Char('q') | KeyCode::Esc => {
                    app.should_quit = true;
                }
                KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                    app.should_quit = true;
                }
                KeyCode::Up | KeyCode::Char('k') => {
                    app.move_up();
                    refresh_turns(app, turns);
                }
                KeyCode::Down | KeyCode::Char('j') => {
                    app.move_down(list_visible);
                    refresh_turns(app, turns);
                }
                KeyCode::Char('J') => app.scroll_detail_down(),
                KeyCode::Char('K') => app.scroll_detail_up(),
                KeyCode::Char('/') => {
                    app.mode = Mode::Filter;
                }
                KeyCode::Char('d') => {
                    if app.selected_session().is_some() {
                        app.mode = Mode::ConfirmDelete;
                    }
                }
                KeyCode::Char('r') => {
                    if let Some(s) = app.selected_session() {
                        app.rename_input = s.title.clone();
                        app.mode = Mode::Rename;
                    }
                }
                _ => {}
            },

            Mode::Filter => match key.code {
                KeyCode::Esc => {
                    app.filter.clear();
                    app.apply_filter();
                    refresh_turns(app, turns);
                    app.mode = Mode::Normal;
                }
                KeyCode::Enter => {
                    app.mode = Mode::Normal;
                    refresh_turns(app, turns);
                }
                KeyCode::Backspace => {
                    app.filter.pop();
                    app.apply_filter();
                    refresh_turns(app, turns);
                }
                KeyCode::Char(c) => {
                    app.filter.push(c);
                    app.apply_filter();
                    refresh_turns(app, turns);
                }
                _ => {}
            },

            Mode::Rename => match key.code {
                KeyCode::Esc => {
                    app.rename_input.clear();
                    app.mode = Mode::Normal;
                }
                KeyCode::Enter => {
                    app.confirm_rename();
                }
                KeyCode::Backspace => {
                    app.rename_input.pop();
                }
                KeyCode::Char(c) => {
                    app.rename_input.push(c);
                }
                _ => {}
            },

            Mode::ConfirmDelete => match key.code {
                KeyCode::Char('y') | KeyCode::Char('Y') => {
                    app.confirm_delete();
                    refresh_turns(app, turns);
                }
                KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
                    app.mode = Mode::Normal;
                }
                _ => {}
            },
        }

        if app.should_quit {
            break;
        }
    }

    Ok(())
}
