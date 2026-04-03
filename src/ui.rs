use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{
        Block, BorderType, Borders, Cell, Clear, Gauge, Paragraph, Row, Table,
        Tabs, Wrap,
    },
    Frame,
};

use crate::app::{AddField, App, Popup, ServiceStatus, Tab};

// ── Palette ──────────────────────────────────────────────────────────────────
const C_BG: Color = Color::Rgb(15, 17, 26);
const C_SURFACE: Color = Color::Rgb(22, 27, 42);
const C_BORDER: Color = Color::Rgb(45, 55, 85);
const C_ACCENT: Color = Color::Rgb(82, 139, 255);
const C_ACCENT2: Color = Color::Rgb(120, 220, 180);
const C_TEXT: Color = Color::Rgb(210, 218, 240);
const C_DIM: Color = Color::Rgb(100, 112, 150);
const C_GREEN: Color = Color::Rgb(80, 200, 120);
const C_RED: Color = Color::Rgb(230, 80, 80);
const C_YELLOW: Color = Color::Rgb(230, 190, 60);
const C_SELECTED_BG: Color = Color::Rgb(35, 50, 90);

pub fn render(f: &mut Frame, app: &App) {
    let area = f.area();

    // Background fill
    f.render_widget(
        Block::default().style(Style::default().bg(C_BG)),
        area,
    );

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // header / tabs
            Constraint::Min(0),    // content
            Constraint::Length(3), // footer
        ])
        .split(area);

    render_header(f, app, chunks[0]);
    render_content(f, app, chunks[1]);
    render_footer(f, app, chunks[2]);

    // Overlay popups last
    if app.popup != Popup::None {
        render_popup(f, app, area);
    }
}

// ── Header / Tabs ─────────────────────────────────────────────────────────────

fn render_header(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(22), Constraint::Min(0)])
        .split(area);

    // Logo / title
    let title = Paragraph::new(Line::from(vec![
        Span::styled("◈ ", Style::default().fg(C_ACCENT)),
        Span::styled("DANTE PROXY", Style::default().fg(C_TEXT).add_modifier(Modifier::BOLD)),
        Span::styled(" MANAGER", Style::default().fg(C_DIM)),
    ]))
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(C_BORDER))
            .style(Style::default().bg(C_SURFACE)),
    )
    .alignment(Alignment::Center);
    f.render_widget(title, chunks[0]);

    // Tabs
    let titles: Vec<Line> = Tab::titles()
        .iter()
        .map(|t| Line::from(Span::styled(*t, Style::default().fg(C_DIM))))
        .collect();

    let tabs = Tabs::new(titles)
        .select(app.tab.index())
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(C_BORDER))
                .style(Style::default().bg(C_SURFACE)),
        )
        .highlight_style(
            Style::default()
                .fg(C_ACCENT)
                .bg(C_SELECTED_BG)
                .add_modifier(Modifier::BOLD),
        )
        .divider(Span::styled(" │ ", Style::default().fg(C_BORDER)));
    f.render_widget(tabs, chunks[1]);
}

// ── Footer ────────────────────────────────────────────────────────────────────

fn render_footer(f: &mut Frame, app: &App, area: Rect) {
    let keys = match app.tab {
        Tab::Users => vec![
            ("Tab", "Switch tab"),
            ("↑↓", "Select"),
            ("a", "Add user"),
            ("d", "Delete"),
            ("p", "Password"),
            ("r", "Refresh"),
            ("q", "Quit"),
        ],
        Tab::Status => vec![
            ("Tab", "Switch tab"),
            ("s", "Start"),
            ("S", "Stop"),
            ("R", "Restart"),
            ("r", "Refresh"),
            ("q", "Quit"),
        ],
        Tab::Config => vec![
            ("Tab", "Switch tab"),
            ("↑↓", "Scroll"),
            ("r", "Refresh"),
            ("q", "Quit"),
        ],
        Tab::Logs => vec![
            ("Tab", "Switch tab"),
            ("↑↓", "Scroll"),
            ("G", "Follow"),
            ("r", "Refresh"),
            ("q", "Quit"),
        ],
    };

    let mut spans: Vec<Span> = vec![Span::styled(" ", Style::default())];
    for (key, desc) in &keys {
        spans.push(Span::styled(
            format!(" {} ", key),
            Style::default().fg(C_BG).bg(C_ACCENT).add_modifier(Modifier::BOLD),
        ));
        spans.push(Span::styled(
            format!(" {}  ", desc),
            Style::default().fg(C_DIM),
        ));
    }

    // service status pill on right
    let status_label = app.service_status.label();
    let status_color = match app.service_status {
        ServiceStatus::Running => C_GREEN,
        ServiceStatus::Stopped => C_YELLOW,
        ServiceStatus::Failed => C_RED,
        ServiceStatus::Unknown => C_DIM,
    };
    spans.push(Span::styled(
        format!("  ● {} ", status_label),
        Style::default().fg(status_color).add_modifier(Modifier::BOLD),
    ));

    let footer = Paragraph::new(Line::from(spans))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(C_BORDER))
                .style(Style::default().bg(C_SURFACE)),
        );
    f.render_widget(footer, area);
}

// ── Content dispatcher ────────────────────────────────────────────────────────

fn render_content(f: &mut Frame, app: &App, area: Rect) {
    match app.tab {
        Tab::Users => render_users(f, app, area),
        Tab::Status => render_status(f, app, area),
        Tab::Config => render_config(f, app, area),
        Tab::Logs => render_logs(f, app, area),
    }
}

// ── Users tab ─────────────────────────────────────────────────────────────────

fn render_users(f: &mut Frame, app: &App, area: Rect) {
    let header_cells = ["#", "Username", "UID", "Shell", "Status"]
        .iter()
        .map(|h| {
            Cell::from(*h).style(
                Style::default()
                    .fg(C_ACCENT)
                    .add_modifier(Modifier::BOLD | Modifier::UNDERLINED),
            )
        });
    let header = Row::new(header_cells).height(1).bottom_margin(1);

    let rows: Vec<Row> = app
        .users
        .iter()
        .enumerate()
        .map(|(i, u)| {
            let selected = i == app.user_selected;
            let row_style = if selected {
                Style::default().bg(C_SELECTED_BG).fg(C_TEXT)
            } else {
                Style::default().fg(C_TEXT)
            };

            let status_span = if u.locked {
                Span::styled("● locked", Style::default().fg(C_RED))
            } else {
                Span::styled("● active", Style::default().fg(C_GREEN))
            };

            let idx_span = if selected {
                Span::styled(
                    format!(" ▶ {}", i + 1),
                    Style::default().fg(C_ACCENT).add_modifier(Modifier::BOLD),
                )
            } else {
                Span::styled(format!("   {}", i + 1), Style::default().fg(C_DIM))
            };

            Row::new(vec![
                Cell::from(idx_span),
                Cell::from(Span::styled(
                    u.name.clone(),
                    if selected {
                        Style::default().fg(C_ACCENT2).add_modifier(Modifier::BOLD)
                    } else {
                        Style::default().fg(C_TEXT)
                    },
                )),
                Cell::from(Span::styled(u.uid.to_string(), Style::default().fg(C_DIM))),
                Cell::from(Span::styled(
                    u.shell.rsplit('/').next().unwrap_or(&u.shell).to_string(),
                    Style::default().fg(C_DIM),
                )),
                Cell::from(status_span),
            ])
            .style(row_style)
            .height(1)
        })
        .collect();

    let empty_msg = if app.users.is_empty() {
        "  No proxy users found. Press [a] to add one."
    } else {
        ""
    };

    let user_count = format!(" {} user{} ", app.users.len(), if app.users.len() == 1 { "" } else { "s" });

    let table = Table::new(
        rows,
        [
            Constraint::Length(6),
            Constraint::Min(20),
            Constraint::Length(8),
            Constraint::Length(14),
            Constraint::Length(12),
        ],
    )
    .header(header)
    .block(
        Block::default()
            .title(Line::from(vec![
                Span::styled(" Users ", Style::default().fg(C_ACCENT).add_modifier(Modifier::BOLD)),
                Span::styled(&user_count, Style::default().fg(C_DIM)),
            ]))
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(C_BORDER))
            .style(Style::default().bg(C_SURFACE)),
    )
    .column_spacing(1);

    f.render_widget(table, area);

    if app.users.is_empty() {
        let msg = Paragraph::new(empty_msg)
            .style(Style::default().fg(C_DIM))
            .alignment(Alignment::Center);
        let inner = Rect {
            x: area.x + 2,
            y: area.y + area.height / 2,
            width: area.width.saturating_sub(4),
            height: 1,
        };
        f.render_widget(msg, inner);
    }
}

// ── Status tab ────────────────────────────────────────────────────────────────

fn render_status(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(5), Constraint::Min(0)])
        .margin(0)
        .split(area);

    // Status card
    let (status_color, status_icon) = match app.service_status {
        ServiceStatus::Running => (C_GREEN, "●"),
        ServiceStatus::Stopped => (C_YELLOW, "○"),
        ServiceStatus::Failed => (C_RED, "✗"),
        ServiceStatus::Unknown => (C_DIM, "?"),
    };

    let gauge_ratio = match app.service_status {
        ServiceStatus::Running => 1.0,
        ServiceStatus::Failed => 0.0,
        ServiceStatus::Stopped => 0.0,
        ServiceStatus::Unknown => 0.0,
    };

    let gauge = Gauge::default()
        .block(
            Block::default()
                .title(Line::from(vec![
                    Span::styled(format!(" {} ", status_icon), Style::default().fg(status_color)),
                    Span::styled(
                        format!("danted — {} ", app.service_status.label()),
                        Style::default()
                            .fg(status_color)
                            .add_modifier(Modifier::BOLD),
                    ),
                ]))
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(C_BORDER))
                .style(Style::default().bg(C_SURFACE)),
        )
        .gauge_style(Style::default().fg(status_color).bg(C_SURFACE))
        .ratio(gauge_ratio)
        .label("");

    f.render_widget(gauge, chunks[0]);

    // systemctl output
    let output_text: Vec<Line> = app
        .service_output
        .lines()
        .map(|l| {
            let style = if l.contains("Active: active") {
                Style::default().fg(C_GREEN)
            } else if l.contains("Active: failed") || l.contains("error") || l.contains("Error") {
                Style::default().fg(C_RED)
            } else if l.contains("●") || l.contains("Loaded:") || l.contains("Main PID") {
                Style::default().fg(C_ACCENT)
            } else {
                Style::default().fg(C_TEXT)
            };
            Line::from(Span::styled(l.to_string(), style))
        })
        .collect();

    let output = Paragraph::new(output_text)
        .block(
            Block::default()
                .title(Span::styled(
                    " systemctl status danted ",
                    Style::default().fg(C_DIM),
                ))
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(C_BORDER))
                .style(Style::default().bg(C_SURFACE)),
        )
        .wrap(Wrap { trim: false });

    f.render_widget(output, chunks[1]);
}

// ── Config tab ────────────────────────────────────────────────────────────────

fn render_config(f: &mut Frame, app: &App, area: Rect) {
    let lines: Vec<Line> = app
        .config_text
        .lines()
        .map(|l| {
            if l.trim_start().starts_with('#') {
                Line::from(Span::styled(l.to_string(), Style::default().fg(C_DIM)))
            } else if l.contains('{') || l.contains('}') {
                Line::from(Span::styled(l.to_string(), Style::default().fg(C_ACCENT2)))
            } else {
                // keyword coloring
                let parts: Vec<Span> = l
                    .splitn(2, ':')
                    .enumerate()
                    .map(|(i, part)| {
                        if i == 0 {
                            Span::styled(
                                part.to_string(),
                                Style::default().fg(C_ACCENT).add_modifier(Modifier::BOLD),
                            )
                        } else {
                            Span::styled(
                                format!(":{}", part),
                                Style::default().fg(C_TEXT),
                            )
                        }
                    })
                    .collect();
                Line::from(parts)
            }
        })
        .collect();

    let line_count = lines.len();

    let config = Paragraph::new(lines)
        .block(
            Block::default()
                .title(Line::from(vec![
                    Span::styled(" /etc/danted.conf ", Style::default().fg(C_ACCENT).add_modifier(Modifier::BOLD)),
                    Span::styled(format!(" ({} lines) ", line_count), Style::default().fg(C_DIM)),
                ]))
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(C_BORDER))
                .style(Style::default().bg(C_SURFACE)),
        )
        .scroll((app.config_scroll, 0))
        .wrap(Wrap { trim: false });

    f.render_widget(config, area);
}

// ── Logs tab ──────────────────────────────────────────────────────────────────

fn render_logs(f: &mut Frame, app: &App, area: Rect) {
    let lines: Vec<Line> = app
        .logs
        .iter()
        .map(|l| {
            let style = if l.contains("error") || l.contains("Error") || l.contains("FAILED") {
                Style::default().fg(C_RED)
            } else if l.contains("warning") || l.contains("Warning") {
                Style::default().fg(C_YELLOW)
            } else if l.contains("started") || l.contains("Starting") || l.contains("Active") {
                Style::default().fg(C_GREEN)
            } else {
                Style::default().fg(C_TEXT)
            };
            Line::from(Span::styled(l.clone(), style))
        })
        .collect();

    let follow_indicator = if app.logs_follow {
        Span::styled(" [following] ", Style::default().fg(C_ACCENT2))
    } else {
        Span::styled(" [paused - G to follow] ", Style::default().fg(C_YELLOW))
    };

    let logs = Paragraph::new(lines)
        .block(
            Block::default()
                .title(Line::from(vec![
                    Span::styled(" journalctl -u danted ", Style::default().fg(C_ACCENT).add_modifier(Modifier::BOLD)),
                    follow_indicator,
                ]))
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(C_BORDER))
                .style(Style::default().bg(C_SURFACE)),
        )
        .scroll((app.logs_scroll, 0))
        .wrap(Wrap { trim: false });

    f.render_widget(logs, area);
}

// ── Popups ────────────────────────────────────────────────────────────────────

fn render_popup(f: &mut Frame, app: &App, area: Rect) {
    match &app.popup {
        Popup::None => {}

        Popup::AddUser { username, password, focused_field } => {
            let popup_area = centered_rect(50, 14, area);
            f.render_widget(Clear, popup_area);

            let block = Block::default()
                .title(Span::styled(
                    " Add Proxy User ",
                    Style::default().fg(C_ACCENT).add_modifier(Modifier::BOLD),
                ))
                .borders(Borders::ALL)
                .border_type(BorderType::Double)
                .border_style(Style::default().fg(C_ACCENT))
                .style(Style::default().bg(C_SURFACE));

            f.render_widget(block, popup_area);

            let inner = Rect {
                x: popup_area.x + 2,
                y: popup_area.y + 2,
                width: popup_area.width.saturating_sub(4),
                height: popup_area.height.saturating_sub(4),
            };

            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Length(1), // label
                    Constraint::Length(1), // username field
                    Constraint::Length(1), // spacer
                    Constraint::Length(1), // label
                    Constraint::Length(1), // password field
                    Constraint::Length(1), // spacer
                    Constraint::Length(1), // hint
                ])
                .split(inner);

            // Username
            f.render_widget(
                Paragraph::new("Username:").style(Style::default().fg(C_DIM)),
                chunks[0],
            );
            let user_style = if *focused_field == AddField::Username {
                Style::default().fg(C_ACCENT2).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(C_TEXT)
            };
            let cursor = if *focused_field == AddField::Username { "█" } else { "" };
            f.render_widget(
                Paragraph::new(format!("> {}{}", username, cursor)).style(user_style),
                chunks[1],
            );

            // Password
            f.render_widget(
                Paragraph::new("Password:").style(Style::default().fg(C_DIM)),
                chunks[3],
            );
            let pass_style = if *focused_field == AddField::Password {
                Style::default().fg(C_ACCENT2).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(C_TEXT)
            };
            let pass_cursor = if *focused_field == AddField::Password { "█" } else { "" };
            let masked: String = "●".repeat(password.len());
            f.render_widget(
                Paragraph::new(format!("> {}{}", masked, pass_cursor)).style(pass_style),
                chunks[4],
            );

            f.render_widget(
                Paragraph::new("Tab: switch fields  Enter: confirm  Esc: cancel")
                    .style(Style::default().fg(C_DIM)),
                chunks[6],
            );
        }

        Popup::ChangePassword { username, password } => {
            let popup_area = centered_rect(50, 10, area);
            f.render_widget(Clear, popup_area);

            let block = Block::default()
                .title(Span::styled(
                    format!(" Change Password: {} ", username),
                    Style::default().fg(C_ACCENT).add_modifier(Modifier::BOLD),
                ))
                .borders(Borders::ALL)
                .border_type(BorderType::Double)
                .border_style(Style::default().fg(C_ACCENT))
                .style(Style::default().bg(C_SURFACE));
            f.render_widget(block, popup_area);

            let inner = Rect {
                x: popup_area.x + 2,
                y: popup_area.y + 2,
                width: popup_area.width.saturating_sub(4),
                height: popup_area.height.saturating_sub(4),
            };

            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Length(1),
                    Constraint::Length(1),
                    Constraint::Length(1),
                    Constraint::Length(1),
                ])
                .split(inner);

            f.render_widget(
                Paragraph::new("New Password:").style(Style::default().fg(C_DIM)),
                chunks[0],
            );
            let masked: String = "●".repeat(password.len());
            f.render_widget(
                Paragraph::new(format!("> {}█", masked))
                    .style(Style::default().fg(C_ACCENT2).add_modifier(Modifier::BOLD)),
                chunks[1],
            );
            f.render_widget(
                Paragraph::new("Enter: confirm  Esc: cancel").style(Style::default().fg(C_DIM)),
                chunks[3],
            );
        }

        Popup::ConfirmDelete { username } => {
            let popup_area = centered_rect(44, 8, area);
            f.render_widget(Clear, popup_area);

            let block = Block::default()
                .title(Span::styled(
                    " Confirm Delete ",
                    Style::default().fg(C_RED).add_modifier(Modifier::BOLD),
                ))
                .borders(Borders::ALL)
                .border_type(BorderType::Double)
                .border_style(Style::default().fg(C_RED))
                .style(Style::default().bg(C_SURFACE));
            f.render_widget(block, popup_area);

            let inner = Rect {
                x: popup_area.x + 2,
                y: popup_area.y + 2,
                width: popup_area.width.saturating_sub(4),
                height: popup_area.height.saturating_sub(4),
            };

            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([Constraint::Length(1), Constraint::Length(1), Constraint::Length(1)])
                .split(inner);

            f.render_widget(
                Paragraph::new(format!("Delete user \"{}\"?", username))
                    .style(Style::default().fg(C_TEXT))
                    .alignment(Alignment::Center),
                chunks[0],
            );
            f.render_widget(
                Paragraph::new("This will remove the system user permanently.")
                    .style(Style::default().fg(C_DIM))
                    .alignment(Alignment::Center),
                chunks[1],
            );
            f.render_widget(
                Paragraph::new("Enter: confirm  Esc: cancel")
                    .style(Style::default().fg(C_DIM))
                    .alignment(Alignment::Center),
                chunks[2],
            );
        }

        Popup::Message { text, is_error } => {
            let popup_area = centered_rect(50, 7, area);
            f.render_widget(Clear, popup_area);

            let (title, border_color) = if *is_error {
                (" Error ", C_RED)
            } else {
                (" Success ", C_GREEN)
            };

            let block = Block::default()
                .title(Span::styled(
                    title,
                    Style::default().fg(border_color).add_modifier(Modifier::BOLD),
                ))
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(border_color))
                .style(Style::default().bg(C_SURFACE));
            f.render_widget(block, popup_area);

            let inner = Rect {
                x: popup_area.x + 2,
                y: popup_area.y + 2,
                width: popup_area.width.saturating_sub(4),
                height: popup_area.height.saturating_sub(4),
            };
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([Constraint::Min(1), Constraint::Length(1)])
                .split(inner);

            f.render_widget(
                Paragraph::new(text.as_str())
                    .style(Style::default().fg(C_TEXT))
                    .wrap(Wrap { trim: true })
                    .alignment(Alignment::Center),
                chunks[0],
            );
            f.render_widget(
                Paragraph::new("Press any key to dismiss")
                    .style(Style::default().fg(C_DIM))
                    .alignment(Alignment::Center),
                chunks[1],
            );
        }
    }
}

// ── Helpers ───────────────────────────────────────────────────────────────────

/// Return a centered rectangle of `percent_x`% width and `height` lines.
fn centered_rect(percent_x: u16, height: u16, r: Rect) -> Rect {
    let popup_width = r.width * percent_x / 100;
    let popup_x = r.x + (r.width - popup_width) / 2;
    let popup_y = r.y + (r.height.saturating_sub(height)) / 2;
    Rect {
        x: popup_x,
        y: popup_y,
        width: popup_width,
        height: height.min(r.height),
    }
}
