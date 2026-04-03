mod app;
mod config;
mod logs;
mod service;
mod ui;
mod users;

use std::io;
use std::time::{Duration, Instant};

use anyhow::Result;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};

use app::{AddField, App, Popup, Tab};

const TICK_RATE: Duration = Duration::from_millis(250);
const REFRESH_INTERVAL: Duration = Duration::from_secs(5);

fn main() -> Result<()> {
    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new();
    initial_load(&mut app);

    let result = run_app(&mut terminal, &mut app);

    // Restore terminal
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    if let Err(e) = result {
        eprintln!("Error: {}", e);
    }

    Ok(())
}

fn initial_load(app: &mut App) {
    reload_users(app);
    reload_status(app);
    reload_config(app);
    reload_logs(app);
}

fn reload_users(app: &mut App) {
    match users::list_proxy_users() {
        Ok(u) => {
            if app.user_selected >= u.len() && !u.is_empty() {
                app.user_selected = u.len() - 1;
            }
            app.users = u;
        }
        Err(e) => app.show_message(format!("Failed to load users: {}", e), true),
    }
}

fn reload_status(app: &mut App) {
    match service::get_status() {
        Ok((status, output)) => {
            app.service_status = status;
            app.service_output = output;
        }
        Err(e) => {
            app.service_output = format!("Error: {}", e);
        }
    }
}

fn reload_config(app: &mut App) {
    match config::read_config() {
        Ok(text) => app.config_text = text,
        Err(e) => app.config_text = format!("# Error reading config\n# {}", e),
    }
}

fn reload_logs(app: &mut App) {
    match logs::fetch_logs(200) {
        Ok(lines) => {
            app.logs = lines;
            if app.logs_follow {
                app.logs_scroll_bottom();
            }
        }
        Err(e) => {
            app.logs = vec![format!("Error fetching logs: {}", e)];
        }
    }
}

fn run_app<B: ratatui::backend::Backend>(
    terminal: &mut Terminal<B>,
    app: &mut App,
) -> Result<()> {
    let mut last_refresh = Instant::now();

    loop {
        terminal.draw(|f| ui::render(f, app))?;

        // Auto-refresh every REFRESH_INTERVAL
        if last_refresh.elapsed() >= REFRESH_INTERVAL {
            reload_status(app);
            if app.tab == Tab::Logs {
                reload_logs(app);
            }
            last_refresh = Instant::now();
        }

        let timeout = TICK_RATE
            .checked_sub(last_refresh.elapsed())
            .unwrap_or(Duration::ZERO);

        if event::poll(timeout)? {
            if let Event::Key(key) = event::read()? {
                handle_key(app, key.code, key.modifiers);
            }
        }

        if app.should_quit {
            break;
        }
    }

    Ok(())
}

fn handle_key(app: &mut App, code: KeyCode, modifiers: KeyModifiers) {
    // ── Popup mode ─────────────────────────────────────────────────────────
    match &app.popup.clone() {
        Popup::Message { .. } => {
            app.close_popup();
            return;
        }

        Popup::ConfirmDelete { username } => {
            let username = username.clone();
            match code {
                KeyCode::Enter => {
                    match users::delete_user(&username) {
                        Ok(_) => {
                            app.close_popup();
                            reload_users(app);
                            app.show_message(format!("User '{}' deleted.", username), false);
                        }
                        Err(e) => {
                            app.close_popup();
                            app.show_message(format!("Delete failed: {}", e), true);
                        }
                    }
                }
                KeyCode::Esc => app.close_popup(),
                _ => {}
            }
            return;
        }

        Popup::ChangePassword { username, password } => {
            let username = username.clone();
            let mut password = password.clone();
            match code {
                KeyCode::Enter => {
                    if password.is_empty() {
                        app.show_message("Password cannot be empty.", true);
                        return;
                    }
                    match users::set_password(&username, &password) {
                        Ok(_) => {
                            app.close_popup();
                            app.show_message(
                                format!("Password changed for '{}'.", username),
                                false,
                            );
                        }
                        Err(e) => {
                            app.close_popup();
                            app.show_message(format!("Failed: {}", e), true);
                        }
                    }
                }
                KeyCode::Esc => app.close_popup(),
                KeyCode::Backspace => {
                    password.pop();
                    app.popup = Popup::ChangePassword { username, password };
                }
                KeyCode::Char(c) => {
                    password.push(c);
                    app.popup = Popup::ChangePassword { username, password };
                }
                _ => {}
            }
            return;
        }

        Popup::AddUser { username, password, focused_field } => {
            let mut username = username.clone();
            let mut password = password.clone();
            let mut focused = focused_field.clone();
            match code {
                KeyCode::Enter => {
                    if username.is_empty() {
                        app.show_message("Username cannot be empty.", true);
                        return;
                    }
                    if password.is_empty() {
                        app.show_message("Password cannot be empty.", true);
                        return;
                    }
                    match users::add_user(&username, &password) {
                        Ok(_) => {
                            app.close_popup();
                            reload_users(app);
                            app.show_message(
                                format!("User '{}' created successfully.", username),
                                false,
                            );
                        }
                        Err(e) => {
                            app.close_popup();
                            app.show_message(format!("Failed to add user: {}", e), true);
                        }
                    }
                }
                KeyCode::Tab => {
                    focused = if focused == AddField::Username {
                        AddField::Password
                    } else {
                        AddField::Username
                    };
                    app.popup = Popup::AddUser { username, password, focused_field: focused };
                }
                KeyCode::Esc => app.close_popup(),
                KeyCode::Backspace => {
                    if focused == AddField::Username {
                        username.pop();
                    } else {
                        password.pop();
                    }
                    app.popup = Popup::AddUser { username, password, focused_field: focused };
                }
                KeyCode::Char(c) => {
                    if focused == AddField::Username {
                        username.push(c);
                    } else {
                        password.push(c);
                    }
                    app.popup = Popup::AddUser { username, password, focused_field: focused };
                }
                _ => {}
            }
            return;
        }

        Popup::None => {}
    }

    // ── Normal mode ────────────────────────────────────────────────────────
    match code {
        KeyCode::Char('q') => app.should_quit = true,
        KeyCode::Char('c') if modifiers.contains(KeyModifiers::CONTROL) => app.should_quit = true,

        KeyCode::Tab => app.next_tab(),
        KeyCode::BackTab => app.prev_tab(),
        KeyCode::Char('1') => app.select_tab(Tab::Users),
        KeyCode::Char('2') => app.select_tab(Tab::Status),
        KeyCode::Char('3') => app.select_tab(Tab::Config),
        KeyCode::Char('4') => app.select_tab(Tab::Logs),

        KeyCode::Char('r') => match app.tab {
            Tab::Users => reload_users(app),
            Tab::Status => reload_status(app),
            Tab::Config => reload_config(app),
            Tab::Logs => reload_logs(app),
        },

        _ => handle_tab_key(app, code),
    }
}

fn handle_tab_key(app: &mut App, code: KeyCode) {
    match app.tab {
        Tab::Users => match code {
            KeyCode::Up | KeyCode::Char('k') => app.user_up(),
            KeyCode::Down | KeyCode::Char('j') => app.user_down(),
            KeyCode::Char('a') => app.open_add_user(),
            KeyCode::Char('d') | KeyCode::Delete => app.open_confirm_delete(),
            KeyCode::Char('p') => app.open_change_password(),
            _ => {}
        },

        Tab::Status => match code {
            KeyCode::Char('s') => {
                match service::start() {
                    Ok(msg) => app.show_message(msg, false),
                    Err(e) => app.show_message(e.to_string(), true),
                }
                reload_status(app);
            }
            KeyCode::Char('S') => {
                match service::stop() {
                    Ok(msg) => app.show_message(msg, false),
                    Err(e) => app.show_message(e.to_string(), true),
                }
                reload_status(app);
            }
            KeyCode::Char('R') => {
                match service::restart() {
                    Ok(msg) => app.show_message(msg, false),
                    Err(e) => app.show_message(e.to_string(), true),
                }
                reload_status(app);
            }
            _ => {}
        },

        Tab::Config => match code {
            KeyCode::Up | KeyCode::Char('k') => app.config_scroll_up(),
            KeyCode::Down | KeyCode::Char('j') => app.config_scroll_down(),
            KeyCode::PageUp => {
                for _ in 0..10 { app.config_scroll_up(); }
            }
            KeyCode::PageDown => {
                for _ in 0..10 { app.config_scroll_down(); }
            }
            _ => {}
        },

        Tab::Logs => match code {
            KeyCode::Up | KeyCode::Char('k') => app.logs_scroll_up(),
            KeyCode::Down | KeyCode::Char('j') => app.logs_scroll_down(),
            KeyCode::Char('G') => app.logs_scroll_bottom(),
            KeyCode::PageUp => {
                for _ in 0..10 { app.logs_scroll_up(); }
            }
            KeyCode::PageDown => {
                for _ in 0..10 { app.logs_scroll_down(); }
            }
            _ => {}
        },
    }
}
