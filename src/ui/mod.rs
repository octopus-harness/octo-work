pub mod files;
pub mod modals;
pub mod preview;
pub mod workspaces;

use crate::app::{App, Pane};
use crate::format::format_bytes;
use crate::models::Scope;
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Paragraph},
    Frame,
};

// Tokyo Midnight Color Palette
pub const BG_MAIN: Color = Color::Rgb(0x1a, 0x1b, 0x26);
pub const BG_DARK: Color = Color::Rgb(0x16, 0x16, 0x1e);
pub const BG_HIGHLIGHT: Color = Color::Rgb(0x28, 0x34, 0x57);
pub const BG_ALT: Color = Color::Rgb(0x1f, 0x23, 0x35);
pub const FG_MAIN: Color = Color::Rgb(0xc0, 0xca, 0xf5);
pub const FG_MUTED: Color = Color::Rgb(0x56, 0x5f, 0x89);
pub const ACCENT_BLUE: Color = Color::Rgb(0x7a, 0xa2, 0xf7);
pub const ACCENT_CYAN: Color = Color::Rgb(0x7d, 0xcf, 0xff);
pub const ACCENT_GREEN: Color = Color::Rgb(0x9e, 0xce, 0x6a);
pub const ACCENT_YELLOW: Color = Color::Rgb(0xe0, 0xaf, 0x68);
pub const ACCENT_RED: Color = Color::Rgb(0xf7, 0x76, 0x8e);
pub const ACCENT_MAGENTA: Color = Color::Rgb(0xbb, 0x9a, 0xf7);

pub fn render(f: &mut Frame, app: &App) {
    let area = f.area();
    f.render_widget(Block::default().style(Style::default().bg(BG_MAIN)), area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(1),
        ])
        .split(area);

    render_header(f, app, chunks[0]);

    // 3-Pane Body
    let body_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(28),
            Constraint::Percentage(32),
            Constraint::Percentage(40),
        ])
        .split(chunks[1]);

    workspaces::render(f, app, body_chunks[0]);
    files::render(f, app, body_chunks[1]);
    preview::render(f, app, body_chunks[2]);

    render_footer(f, app, chunks[2]);

    // Modals overlay
    modals::render(f, app);
}

fn render_header(f: &mut Frame, app: &App, area: Rect) {
    let root_badge = format!(" [Root: {}] ", app.config.root_dir.display());

    let (active_count, archive_count, total_bytes) = match app.scope {
        Scope::Active => {
            let active = app.all_workspaces.len();
            let bytes: u64 = app.all_workspaces.iter().map(|w| w.total_bytes).sum();
            (active.to_string(), "?".to_string(), bytes)
        }
        Scope::Archive => {
            let archive = app.all_workspaces.len();
            let bytes: u64 = app.all_workspaces.iter().map(|w| w.total_bytes).sum();
            ("?".to_string(), archive.to_string(), bytes)
        }
    };

    let stats_text = format!(
        "Active: {} · Archived: {} · Size: {}",
        active_count,
        archive_count,
        format_bytes(total_bytes)
    );

    let mut spans = vec![
        Span::styled(
            " \u{f34d} WORK ",
            Style::default()
                .fg(BG_DARK)
                .bg(ACCENT_BLUE)
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw(" "),
        Span::styled(
            root_badge,
            Style::default()
                .fg(ACCENT_YELLOW)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(format!(" · {}", stats_text), Style::default().fg(FG_MAIN)),
    ];

    if let Some(query) = &app.search_query {
        spans.push(Span::styled(
            format!(" · [Filter: \"{}\"] (Esc to clear)", query),
            Style::default()
                .fg(ACCENT_YELLOW)
                .add_modifier(Modifier::BOLD),
        ));
    }

    let p = Paragraph::new(Line::from(spans)).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Plain)
            .border_style(Style::default().fg(FG_MUTED))
            .style(Style::default().bg(BG_DARK)),
    );
    f.render_widget(p, area);
}

fn render_footer(f: &mut Frame, app: &App, area: Rect) {
    let status_span = if let Some((msg, is_error)) = &app.status {
        let color = if *is_error { ACCENT_RED } else { ACCENT_GREEN };
        Span::styled(
            format!(" ● {} ", msg),
            Style::default().fg(color).add_modifier(Modifier::BOLD),
        )
    } else {
        let focus_hint = match app.focused_pane {
            Pane::Workspaces => "Pane 1 (Workspaces): j/k: nav | Enter: files | a: new | A: archive/restore | r: rename | d: del | y: yank",
            Pane::Files => "Pane 2 (Files): j/k: nav | Enter: preview | n: new | r: rename | d: del | e: $EDITOR | y: yank",
            Pane::Preview => "Pane 3 (Preview): j/k/d/u: scroll | v: raw/styled | e: $EDITOR | y: yank path | Y: yank text",
        };
        Span::styled(format!(" {} ", focus_hint), Style::default().fg(FG_MUTED))
    };

    let key_hints_str = "1/2/3: panes | Tab/s: scope | /: filter | ?: help | q: quit ";
    let key_hints = Span::styled(key_hints_str, Style::default().fg(FG_MUTED));

    let total_width = area.width as usize;
    let left_len = status_span.content.len();
    let right_len = key_hints.content.len();
    let pad = total_width.saturating_sub(left_len + right_len);

    let line = Line::from(vec![
        status_span,
        Span::raw(" ".repeat(pad)),
        key_hints,
    ]);

    f.render_widget(Paragraph::new(line), area);
}
