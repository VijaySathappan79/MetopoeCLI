use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Rect},
    style::{Color, Modifier, Style},
    symbols::border,
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Widget},
    Frame,
};
use serde::{Deserialize, Serialize};

use crate::game::{Difficulty, Game, GameState};
use crate::score::{BoardSize, ScoreStore};

// ---------------------------------------------------------------------------
// Theme — modern, colorful palettes
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    Neon,
    Nokia,
    Mono,
}

impl Theme {
    pub const fn next(self) -> Self {
        match self {
            Theme::Neon => Theme::Nokia,
            Theme::Nokia => Theme::Mono,
            Theme::Mono => Theme::Neon,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Theme::Neon => "NEON",
            Theme::Nokia => "NOKIA",
            Theme::Mono => "MONO",
        }
    }

    pub fn palette(self) -> Palette {
        match self {
            Theme::Neon => Palette {
                page_bg: Color::Rgb(8, 8, 16),
                frame: Color::Rgb(138, 43, 226),
                bright: Color::Rgb(0, 255, 255),
                text: Color::Rgb(220, 220, 255),
                dim: Color::Rgb(110, 110, 160),
                lcd_bg: Color::Rgb(16, 16, 28),
                ink: Color::Rgb(255, 20, 147),
                ink_dim: Color::Rgb(180, 20, 120),
                accent: Color::Rgb(57, 255, 20),
                snake_head: Color::Rgb(0, 255, 255),
                snake_body: Color::Rgb(138, 43, 226),
                food: Color::Rgb(255, 20, 147),
            },
            Theme::Nokia => Palette {
                page_bg: Color::Rgb(6, 11, 8),
                frame: Color::Rgb(62, 100, 70),
                bright: Color::Rgb(205, 240, 202),
                text: Color::Rgb(155, 192, 158),
                dim: Color::Rgb(88, 122, 94),
                lcd_bg: Color::Rgb(176, 208, 166),
                ink: Color::Rgb(22, 47, 30),
                ink_dim: Color::Rgb(92, 128, 94),
                accent: Color::Rgb(137, 222, 143),
                snake_head: Color::Rgb(22, 47, 30),
                snake_body: Color::Rgb(88, 122, 94),
                food: Color::Rgb(22, 47, 30),
            },
            Theme::Mono => Palette {
                page_bg: Color::Rgb(8, 8, 8),
                frame: Color::Rgb(116, 116, 116),
                bright: Color::Rgb(244, 244, 244),
                text: Color::Rgb(198, 198, 198),
                dim: Color::Rgb(122, 122, 122),
                lcd_bg: Color::Rgb(226, 226, 226),
                ink: Color::Rgb(12, 12, 12),
                ink_dim: Color::Rgb(105, 105, 105),
                accent: Color::Rgb(255, 255, 255),
                snake_head: Color::Rgb(12, 12, 12),
                snake_body: Color::Rgb(105, 105, 105),
                food: Color::Rgb(12, 12, 12),
            },
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub page_bg: Color,
    pub frame: Color,
    pub bright: Color,
    pub text: Color,
    pub dim: Color,
    pub lcd_bg: Color,
    pub ink: Color,
    pub ink_dim: Color,
    pub accent: Color,
    pub snake_head: Color,
    pub snake_body: Color,
    pub food: Color,
}

// ---------------------------------------------------------------------------
// Layout
// ---------------------------------------------------------------------------

const PAGE_W: u16 = 72;
const PAGE_H: u16 = 30;
const COMPACT_H: u16 = 24;

/// Minimum terminal size required to render the game shell.
pub fn fits(area: Rect) -> bool {
    area.width >= PAGE_W && area.height >= COMPACT_H
}

struct Page {
    outer: Rect,
    inner: Rect,
    compact: bool,
}

fn page_for(area: Rect) -> Option<Page> {
    if !fits(area) {
        return None;
    }

    let compact = area.height < PAGE_H;
    let height = if compact { COMPACT_H } else { PAGE_H };
    let outer = Rect::new(
        area.x + (area.width - PAGE_W) / 2,
        area.y + (area.height - height) / 2,
        PAGE_W,
        height,
    );
    let inner = Rect::new(
        outer.x + 2,
        outer.y + 1,
        outer.width.saturating_sub(4),
        outer.height.saturating_sub(2),
    );

    Some(Page {
        outer,
        inner,
        compact,
    })
}

fn paint(buf: &mut Buffer, rect: Rect, color: Color) {
    let right = rect.x.saturating_add(rect.width).min(buf.area.right());
    let bottom = rect.y.saturating_add(rect.height).min(buf.area.bottom());
    for y in rect.y..bottom {
        for x in rect.x..right {
            let cell = &mut buf[(x, y)];
            cell.set_symbol(" ");
            cell.set_style(Style::default().bg(color));
        }
    }
}

fn draw_shell(buf: &mut Buffer, area: Rect, page: &Page, p: Palette) {
    paint(buf, area, p.page_bg);
    Block::default()
        .borders(Borders::ALL)
        .border_set(border::ROUNDED)
        .border_style(Style::default().fg(p.frame).add_modifier(Modifier::BOLD))
        .render(page.outer, buf);
}

fn center_line(buf: &mut Buffer, area: Rect, y: u16, line: Line<'_>, fg: Color) {
    if y < area.y || y >= area.bottom() {
        return;
    }
    Paragraph::new(line)
        .alignment(Alignment::Center)
        .style(Style::default().fg(fg))
        .render(Rect::new(area.x, y, area.width, 1), buf);
}

fn text_left(buf: &mut Buffer, x: u16, y: u16, text: &str, style: Style) {
    buf.set_string(x, y, text, style);
}

fn text_right(buf: &mut Buffer, area: Rect, y: u16, text: &str, style: Style) {
    let x = area
        .right()
        .saturating_sub(text.len() as u16)
        .max(area.x);
    buf.set_string(x, y, text, style);
}

// ---------------------------------------------------------------------------
// LCD playfield
// ---------------------------------------------------------------------------

fn lcd_rects(page: &Page, grid_w: i32, grid_h: i32, top: u16) -> (Rect, Rect) {
    let width = (grid_w as u16) * 2 + 2;
    let height = grid_h as u16 + 2;
    let x = page.inner.x + (page.inner.width.saturating_sub(width)) / 2;
    let y = page.inner.y + top;
    let lcd = Rect::new(x, y, width, height);
    let inner = Rect::new(x + 1, y + 1, width.saturating_sub(2), height.saturating_sub(2));
    (lcd, inner)
}

fn draw_lcd_frame(buf: &mut Buffer, lcd: Rect, inner: Rect, p: Palette) {
    Block::default()
        .borders(Borders::ALL)
        .border_set(border::PLAIN)
        .style(Style::default().fg(p.ink).bg(p.lcd_bg))
        .render(lcd, buf);
    paint(buf, inner, p.lcd_bg);
}

fn cell_pixels(inner: Rect, grid_w: i32, grid_h: i32, x: i32, y: i32) -> Option<(u16, u16)> {
    if x < 0 || y < 0 || x >= grid_w || y >= grid_h {
        return None;
    }
    Some((inner.x + x as u16 * 2, inner.y + y as u16))
}

fn paint_cell(buf: &mut Buffer, inner: Rect, grid_w: i32, grid_h: i32, x: i32, y: i32, color: Color) {
    let Some((px, py)) = cell_pixels(inner, grid_w, grid_h, x, y) else {
        return;
    };
    let style = Style::default().fg(color).bg(color);
    for dx in 0..2 {
        if px + dx < buf.area.right() {
            buf[(px + dx, py)].set_style(style);
        }
    }
}

fn draw_board(
    buf: &mut Buffer,
    inner: Rect,
    grid_w: i32,
    grid_h: i32,
    game: &Game,
    p: Palette,
    frame_no: u64,
    animation: bool,
) {
    paint(buf, inner, p.lcd_bg);

    let segments: Vec<_> = game.snake().segments().collect();
    for (index, segment) in segments.iter().enumerate() {
        let is_head = index == 0;
        let color = if is_head { p.snake_head } else { p.snake_body };
        paint_cell(buf, inner, grid_w, grid_h, segment.x, segment.y, color);
        // Add a subtle glow to the head
        if is_head && animation {
            for dx in 0..2 {
                let py = segment.y as u16;
                let px = inner.x + segment.x as u16 * 2 + dx;
                if px < buf.area.right() {
                    let cell = &mut buf[(px, py)];
                    cell.set_style(cell.style().add_modifier(Modifier::BOLD));
                }
            }
        }
    }

    if let Some(food) = game.food() {
        if let Some((px, py)) = cell_pixels(inner, grid_w, grid_h, food.x, food.y) {
            let blink = animation && animation_blink(frame_no, 12);
            let fg = if blink { p.food } else { p.ink_dim };
            buf.set_string(
                px,
                py,
                "★",
                Style::default().fg(fg).bg(p.lcd_bg).add_modifier(Modifier::BOLD),
            );
        }
    }
}

fn animation_blink(frame_no: u64, period: u64) -> bool {
    (frame_no / period) % 2 == 0
}

// ---------------------------------------------------------------------------
// Overlays
// ---------------------------------------------------------------------------

fn overlay(
    buf: &mut Buffer,
    inner: Rect,
    p: Palette,
    width: u16,
    height: u16,
) -> Rect {
    let width = width.min(inner.width);
    let height = height.min(inner.height);
    let rect = Rect::new(
        inner.x + (inner.width - width) / 2,
        inner.y + (inner.height - height) / 2,
        width,
        height,
    );

    paint(buf, rect, p.ink);
    Block::default()
        .borders(Borders::ALL)
        .border_set(border::ROUNDED)
        .style(Style::default().fg(p.accent).bg(p.ink).add_modifier(Modifier::BOLD))
        .render(rect, buf);
    rect
}

fn overlay_line(buf: &mut Buffer, rect: Rect, y: u16, line: Line<'_>, fg: Color) {
    let area = Rect::new(
        rect.x + 1,
        rect.y + 1,
        rect.width.saturating_sub(2),
        rect.height.saturating_sub(2),
    );
    center_line(buf, area, y, line, fg);
}

fn draw_pause(buf: &mut Buffer, inner: Rect, game: &Game, p: Palette, selected: usize) {
    let rect = overlay(buf, inner, p, 42, 11);
    overlay_line(
        buf,
        rect,
        rect.y + 2,
        Line::from(Span::styled(
            "⏸  G A M E   P A U S E D",
            Style::default().add_modifier(Modifier::BOLD),
        )),
        p.accent,
    );
    overlay_line(
        buf,
        rect,
        rect.y + 4,
        Line::from(Span::styled(
            format!("SCORE {:03}", game.score()),
            Style::default(),
        )),
        p.bright,
    );

    let items = ["▶  RESUME", "🔄  RESTART", "🏠  MAIN MENU"];
    for (index, item) in items.iter().enumerate() {
        let y = rect.y + 6 + index as u16;
        let highlighted = index == selected;
        let style = if highlighted {
            Style::default()
                .fg(p.ink)
                .bg(p.accent)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(p.text)
        };
        overlay_line(
            buf,
            rect,
            y,
            Line::from(Span::styled(format!("   {:<28}   ", item), style)),
            p.text,
        );
    }
}

fn draw_game_over(
    buf: &mut Buffer,
    inner: Rect,
    game: &Game,
    best: u32,
    new_best: bool,
    p: Palette,
    frame_no: u64,
    selected: usize,
) {
    let rect = overlay(buf, inner, p, 48, 13);
    let pulse = animation_blink(frame_no, 8);

    overlay_line(
        buf,
        rect,
        rect.y + 2,
        Line::from(Span::styled(
            "💀  G A M E   O V E R",
            Style::default().add_modifier(Modifier::BOLD),
        )),
        p.food,
    );
    overlay_line(
        buf,
        rect,
        rect.y + 4,
        Line::from(Span::styled(
            format!("FINAL SCORE  {:03}", game.score()),
            Style::default().add_modifier(Modifier::BOLD),
        )),
        p.bright,
    );
    overlay_line(
        buf,
        rect,
        rect.y + 5,
        Line::from(Span::styled(
            format!("BEST SCORE   {:03}", best.max(game.score())),
            Style::default(),
        )),
        p.text,
    );
    if new_best && pulse {
        overlay_line(
            buf,
            rect,
            rect.y + 6,
            Line::from(Span::styled(
                "⭐  N E W   H I G H   S C O R E  ⭐",
                Style::default().add_modifier(Modifier::BOLD),
            )),
            p.accent,
        );
    }

    let items = ["🎮  PLAY AGAIN", "🏠  MAIN MENU", "🚪  EXIT"];
    for (index, item) in items.iter().enumerate() {
        let y = rect.y + 8 + index as u16;
        let highlighted = index == selected;
        let style = if highlighted {
            Style::default()
                .fg(p.ink)
                .bg(p.accent)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(p.text)
        };
        overlay_line(
            buf,
            rect,
            y,
            Line::from(Span::styled(format!("   {:<30}   ", item), style)),
            p.text,
        );
    }
}

// ---------------------------------------------------------------------------
// Game screen
// ---------------------------------------------------------------------------

pub fn draw_game(
    frame: &mut Frame,
    theme: Theme,
    game: &Game,
    best: u32,
    new_best: bool,
    frame_no: u64,
    animation: bool,
    pause_selected: usize,
    game_over_selected: usize,
) {
    let area = frame.area();
    let p = theme.palette();
    let Some(page) = page_for(area) else {
        draw_too_small(frame, theme, area);
        return;
    };

    let buf = frame.buffer_mut();
    draw_shell(buf, area, &page, p);

    let grid_w = game.grid_w();
    let grid_h = game.grid_h();

    // Title.
    if !page.compact {
        center_line(
            buf,
            page.inner,
            page.inner.y,
            Line::from(Span::styled(
                "S N A K E   / /   3 3 1 0",
                Style::default().add_modifier(Modifier::BOLD),
            )),
            p.bright,
        );
    }

    // Top information panel — spaced across the width so nothing crowds.
    let info_y = if page.compact { page.inner.y } else { page.inner.y + 2 };

    // SCORE on the left.
    let score_text = format!("SCORE {:03}", game.score());
    text_left(
        buf,
        page.inner.x + 2,
        info_y,
        &score_text,
        Style::default().fg(p.bright).add_modifier(Modifier::BOLD),
    );

    // LEVEL · DIFFICULTY in the center.
    let level_text = format!("LEVEL {:01}", game.level());
    let diff_text = game.difficulty().label();
    let center_text = format!("{} · {}", level_text, diff_text);
    let center_x = page.inner.x + page.inner.width / 2 - center_text.len() as u16 / 2;
    text_left(
        buf,
        center_x,
        info_y,
        &center_text,
        Style::default().fg(p.text),
    );

    // SPEED on the right.
    let speed_text = format!("SPEED {}ms", game.tick_ms());
    text_right(
        buf,
        page.inner,
        info_y,
        &speed_text,
        Style::default().fg(p.dim),
    );

    // LCD playfield.
    let top = if page.compact { 3 } else { 5 };
    let (lcd, lcd_inner) = lcd_rects(&page, grid_w, grid_h, top);
    draw_lcd_frame(buf, lcd, lcd_inner, p);
    draw_board(buf, lcd_inner, grid_w, grid_h, game, p, frame_no, animation);

    match game.state() {
        GameState::Running => {}
        GameState::Paused => draw_pause(buf, lcd_inner, game, p, pause_selected),
        GameState::Over => draw_game_over(
            buf,
            lcd_inner, game, best, new_best, p, frame_no, game_over_selected,
        ),
    }

    // Bottom control hints.
    let hints_y = if page.compact {
        page.inner.y + page.inner.height.saturating_sub(2)
    } else {
        page.inner.y + page.inner.height.saturating_sub(3)
    };
    let hints = match game.state() {
        GameState::Running => "↑/W   ↓/S   ←/A   →/D   ·   P PAUSE   R RESTART   Q QUIT",
        GameState::Paused => "↑/↓ NAVIGATE   ENTER SELECT   P RESUME   Q QUIT",
        GameState::Over => "↑/↓ NAVIGATE   ENTER SELECT   Q QUIT",
    };
    center_line(
        buf,
        page.inner,
        hints_y,
        Line::from(Span::styled(hints, Style::default().fg(p.dim))),
        p.dim,
    );
}

// ---------------------------------------------------------------------------
// Boot screen
// ---------------------------------------------------------------------------

pub fn draw_boot(frame: &mut Frame, theme: Theme, progress: f32, frame_no: u64) {
    let area = frame.area();
    let p = theme.palette();
    let Some(page) = page_for(area) else {
        draw_too_small(frame, theme, area);
        return;
    };

    let buf = frame.buffer_mut();
    draw_shell(buf, area, &page, p);

    let title_y = if page.compact {
        page.inner.y
    } else {
        page.inner.y + 1
    };
    center_line(
        buf,
        page.inner,
        title_y,
        Line::from(Span::styled(
            "S N A K E   / /   3 3 1 0",
            Style::default().add_modifier(Modifier::BOLD),
        )),
        p.bright,
    );

    let sub_y = title_y + 1;
    center_line(
        buf,
        page.inner,
        sub_y,
        Line::from(Span::styled(
            "T H E   C L A S S I C   N E V E R   D I E S.",
            Style::default(),
        )),
        p.dim,
    );

    let grid_w = 24;
    let grid_h = 10;
    let top = if page.compact { 4 } else { 6 };
    let (lcd, inner) = lcd_rects(&page, grid_w, grid_h, top);
    draw_lcd_frame(buf, lcd, inner, p);

    // Animated snake crossing the LCD while ROM loads.
    let head_x = -6 + (progress * (grid_w as f32 + 14.0)) as i32;
    let mid = grid_h / 2;
    for i in 0..6 {
        let x = head_x - i;
        let color = if i == 0 { p.snake_head } else { p.snake_body };
        paint_cell(buf, inner, grid_w, grid_h, x, mid, color);
    }
    if let Some((px, py)) = cell_pixels(inner, grid_w, grid_h, grid_w - 8, mid) {
        let fg = if animation_blink(frame_no, 14) { p.food } else { p.ink_dim };
        buf.set_string(
            px,
            py,
            "★",
            Style::default().fg(fg).bg(p.lcd_bg).add_modifier(Modifier::BOLD),
        );
    }

    let progress_y = if page.compact {
        page.inner.y + 16
    } else {
        page.inner.y + 20
    };
    let filled = (progress.clamp(0.0, 1.0) * 26.0).round() as usize;
    let spans = vec![
        Span::styled("[", Style::default().fg(p.dim)),
        Span::styled("█".repeat(filled), Style::default().fg(p.bright)),
        Span::styled("░".repeat(26 - filled), Style::default().fg(p.dim)),
        Span::styled("] ", Style::default().fg(p.dim)),
        Span::styled(
            format!("{:>3}%", (progress.clamp(0.0, 1.0) * 100.0).round() as u32),
            Style::default().fg(p.text),
        ),
    ];
    center_line(buf, page.inner, progress_y, Line::from(spans), p.text);

    let hint_y = progress_y + 1;
    center_line(
        buf,
        page.inner,
        hint_y,
        Line::from(Span::styled(
            "LOADING SNAKE.ROM",
            Style::default().fg(p.dim),
        )),
        p.dim,
    );

    let skip_y = if page.compact {
        page.inner.y + 19
    } else {
        page.inner.y + 24
    };
    center_line(
        buf,
        page.inner,
        skip_y,
        Line::from(Span::styled(
            "PRESS ANY KEY TO SKIP",
            Style::default().fg(p.dim),
        )),
        p.dim,
    );
}

// ---------------------------------------------------------------------------
// Menu
// ---------------------------------------------------------------------------

const MENU_SHORTCUTS: [&str; 6] = ["ENTER", "◀ ▶", "L", "H", "G", "Q"];

const MENU_ICONS: [&str; 6] = ["🎮", "⚡", "🏆", "📖", "⚙️", "🚪"];

pub fn draw_menu(
    frame: &mut Frame,
    theme: Theme,
    difficulty: Difficulty,
    _board_size: BoardSize,
    best: u32,
    sound: bool,
    selected: usize,
) {
    let area = frame.area();
    let p = theme.palette();
    let Some(page) = page_for(area) else {
        draw_too_small(frame, theme, area);
        return;
    };

    let buf = frame.buffer_mut();
    draw_shell(buf, area, &page, p);
    let inner = page.inner;

    let logo_top = if page.compact { inner.y } else { inner.y + 1 };
    for (index, row) in crate::ui::LOGO.iter().enumerate() {
        let y = logo_top + index as u16;
        if y >= inner.bottom() {
            break;
        }
        center_line(
            buf,
            inner,
            y,
            Line::from(Span::styled(*row, Style::default())),
            p.bright,
        );
    }

    let sub_y = logo_top + crate::ui::LOGO.len() as u16 + 1;
    if sub_y < inner.bottom() {
        center_line(
            buf,
            inner,
            sub_y,
            Line::from(Span::styled(
                "T H E   C L A S S I C   N E V E R   D I E S.",
                Style::default(),
            )),
            p.dim,
        );
    }

    // Best score card.
    let best_y = sub_y + 2;
    if best_y < inner.bottom() {
        let card_x = inner.x + (inner.width.saturating_sub(26)) / 2;
        let card_w = 26u16.min(inner.width);
        paint(buf, Rect::new(card_x, best_y, card_w, 3), p.ink);
        Block::default()
            .borders(Borders::ALL)
            .border_set(border::ROUNDED)
            .style(Style::default().fg(p.accent).bg(p.ink))
            .render(Rect::new(card_x, best_y, card_w, 3), buf);
        center_line(
            buf,
            inner,
            best_y + 1,
            Line::from(vec![
                Span::styled("HI-SCORE  ", Style::default().fg(p.dim)),
                Span::styled(
                    format!("{:03}", best),
                    Style::default().fg(p.accent).add_modifier(Modifier::BOLD),
                ),
            ]),
            p.text,
        );
    }

    // Menu list.
    let list_top = best_y + 5;
    for (index, item) in crate::MENU_ITEMS.iter().enumerate() {
        let y = list_top + index as u16;
        if y >= inner.bottom() {
            break;
        }
        let highlighted = index == selected;
        let (prefix, suffix) = if highlighted { ("► ", " ◄") } else { ("  ", "  ") };
        let icon = MENU_ICONS[index];
        let shortcut = MENU_SHORTCUTS[index];
        let value = match index {
            1 => format!("  [{}]", difficulty.label()),
            5 => "".to_string(),
            _ => "".to_string(),
        };
        let style = if highlighted {
            Style::default()
                .fg(p.ink)
                .bg(p.accent)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(p.text)
        };
        let item_text = format!("{}{} {} {}{}", prefix, icon, item, value, suffix);
        buf.set_string(inner.x + 2, y, item_text, style);
        let shortcut_x = inner.x + inner.width.saturating_sub(shortcut.len() as u16) - 1;
        if shortcut_x > inner.x + 26 {
            buf.set_string(shortcut_x, y, shortcut, Style::default().fg(p.dim));
        }
    }

    // Theme / sound row.
    let opt_y = list_top + crate::MENU_ITEMS.len() as u16 + 1;
    if opt_y < inner.bottom() {
        center_line(
            buf,
            inner,
            opt_y,
            Line::from(vec![
                Span::styled("[T] ", Style::default().fg(p.bright)),
                Span::styled(format!("THEME: {}   ", theme.label()), Style::default().fg(p.dim)),
                Span::styled("[M] ", Style::default().fg(p.bright)),
                Span::styled(
                    format!("SOUND: {}", if sound { "ON" } else { "OFF" }),
                    Style::default().fg(p.dim),
                ),
            ]),
            p.text,
        );
    }

    let hint_y = opt_y + 2;
    if hint_y < inner.bottom() {
        center_line(
            buf,
            inner,
            hint_y,
            Line::from(Span::styled(
                "↑/↓ NAVIGATE   ◀/▶ ADJUST   ENTER START",
                Style::default(),
            )),
            p.dim,
        );
    }
    let quit_y = hint_y + 1;
    if quit_y < inner.bottom() {
        center_line(
            buf,
            inner,
            quit_y,
            Line::from(Span::styled("Q QUIT", Style::default())),
            p.dim,
        );
    }
}

// ---------------------------------------------------------------------------
// Settings
// ---------------------------------------------------------------------------

pub fn draw_settings(
    frame: &mut Frame,
    theme: Theme,
    difficulty: Difficulty,
    _theme_dup: Theme,
    sound: bool,
    animation: bool,
    board_size: BoardSize,
    selected: usize,
) {
    let area = frame.area();
    let p = theme.palette();
    let Some(page) = page_for(area) else {
        draw_too_small(frame, theme, area);
        return;
    };

    let buf = frame.buffer_mut();
    draw_shell(buf, area, &page, p);
    let inner = page.inner;

    center_line(
        buf,
        inner,
        inner.y,
        Line::from(Span::styled(
            "⚙️  S E T T I N G S",
            Style::default().add_modifier(Modifier::BOLD),
        )),
        p.bright,
    );

    let items = [
        ("⚡  DIFFICULTY", difficulty.label()),
        ("🎨  THEME", theme.label()),
        ("🔊  SOUND", if sound { "ON" } else { "OFF" }),
        ("✨  ANIMATION", if animation { "ON" } else { "OFF" }),
        ("📐  BOARD SIZE", board_size.label()),
    ];

    let list_top = inner.y + 2;
    for (index, (label, value)) in items.iter().enumerate() {
        let y = list_top + index as u16;
        if y >= inner.bottom() {
            break;
        }
        let highlighted = index == selected;
        let style = if highlighted {
            Style::default()
                .fg(p.ink)
                .bg(p.accent)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(p.text)
        };
        let dim = Style::default().fg(p.dim);
        buf.set_string(inner.x + 4, y, label, dim);
        let value_x = inner.x + 32;
        let entry = format!("  [{}]", value);
        buf.set_string(value_x, y, &entry, style);
        if highlighted {
            let arrow_x = value_x.saturating_sub(2);
            buf.set_string(arrow_x, y, "►", Style::default().fg(p.bright));
        }
    }

    let back_y = list_top + items.len() as u16 + 1;
    if back_y < inner.bottom() {
        center_line(
            buf,
            inner,
            back_y,
            Line::from(Span::styled(
                "BACK   ◀/▶ ADJUST   ↑/↓ NAVIGATE",
                Style::default(),
            )),
            p.dim,
        );
    }
}

// ---------------------------------------------------------------------------
// How to play
// ---------------------------------------------------------------------------

pub fn draw_how_to_play(frame: &mut Frame, theme: Theme) {
    let area = frame.area();
    let p = theme.palette();
    let Some(page) = page_for(area) else {
        draw_too_small(frame, theme, area);
        return;
    };

    let buf = frame.buffer_mut();
    draw_shell(buf, area, &page, p);
    let inner = page.inner;

    // Header card.
    let header_h = 4;
    let header_y = inner.y;
    paint(
        buf,
        Rect::new(inner.x, header_y, inner.width, header_h),
        p.ink,
    );
    Block::default()
        .borders(Borders::ALL)
        .border_set(border::ROUNDED)
        .style(Style::default().fg(p.accent).bg(p.ink).add_modifier(Modifier::BOLD))
        .render(Rect::new(inner.x, header_y, inner.width, header_h), buf);
    center_line(
        buf,
        inner,
        header_y + 1,
        Line::from(Span::styled(
            "📖  H O W   T O   P L A Y",
            Style::default().add_modifier(Modifier::BOLD),
        )),
        p.bright,
    );
    center_line(
        buf,
        inner,
        header_y + 2,
        Line::from(Span::styled(
            "T H E   C L A S S I C   N E V E R   D I E S.",
            Style::default(),
        )),
        p.dim,
    );

    let mut y = header_y + header_h + 1;

    // Objective section.
    y = section_header(buf, inner, y, "🎯  OBJECTIVE", p);
    for line in [
        "   Eat the food (★) to grow your snake longer.",
        "   Avoid the walls and your own body.",
        "   Speed increases as your score rises.",
        "   Survive as long as you can!",
    ] {
        if y >= inner.bottom() {
            break;
        }
        center_line(
            buf,
            inner,
            y,
            Line::from(Span::styled(line, Style::default().fg(p.text))),
            p.text,
        );
        y += 1;
    }
    y += 1;

    // Controls section (two-column layout).
    y = section_header(buf, inner, y, "🎮  CONTROLS", p);
    let controls = [
        ("↑ / W", "Move up"),
        ("↓ / S", "Move down"),
        ("← / A", "Move left"),
        ("→ / D", "Move right"),
        ("P", "Pause / resume"),
        ("R", "Restart"),
        ("Q", "Quit to menu"),
        ("T", "Toggle theme"),
        ("M", "Toggle sound"),
        ("L", "High scores"),
    ];
    let rows = (controls.len() + 1) / 2;
    for row in 0..rows {
        if y >= inner.bottom() {
            break;
        }
        let left = controls.get(row);
        let right = controls.get(row + rows);
        let mut x = inner.x + 2;
        if let Some((key, desc)) = left {
            let key_s = format!("  {:<8}", key);
            buf.set_string(x, y, &key_s, Style::default().fg(p.bright).add_modifier(Modifier::BOLD));
            x += key_s.len() as u16;
            let desc_s = format!("{:<20}", desc);
            buf.set_string(x, y, &desc_s, Style::default().fg(p.text));
            x += desc_s.len() as u16;
        } else {
            let empty = "  ";
            buf.set_string(x, y, empty, Style::default().fg(p.dim));
            x += empty.len() as u16;
            let empty2 = "                      ";
            buf.set_string(x, y, empty2, Style::default().fg(p.dim));
            x += empty2.len() as u16;
        }
        x += 2; // gap
        if let Some((key, desc)) = right {
            let key_s = format!("{:<8}", key);
            buf.set_string(x, y, &key_s, Style::default().fg(p.bright).add_modifier(Modifier::BOLD));
            x += key_s.len() as u16;
            let desc_s = format!("{:<20}", desc);
            buf.set_string(x, y, &desc_s, Style::default().fg(p.text));
        }
        y += 1;
    }
    y += 1;

    // Tips section.
    y = section_header(buf, inner, y, "💡  TIPS", p);
    for line in [
        "   Plan your path ahead — don't trap yourself.",
        "   Use portal walls to wrap around the screen.",
        "   Higher difficulty = faster snake.",
        "   Pause anytime with P to take a break.",
    ] {
        if y >= inner.bottom() {
            break;
        }
        center_line(
            buf,
            inner,
            y,
            Line::from(Span::styled(line, Style::default().fg(p.dim))),
            p.dim,
        );
        y += 1;
    }

    // Footer hint.
    let hint_y = inner.bottom().saturating_sub(2);
    if hint_y > inner.y {
        center_line(
            buf,
            inner,
            hint_y,
            Line::from(Span::styled(
                "PRESS ANY KEY TO RETURN",
                Style::default().fg(p.dim),
            )),
            p.dim,
        );
    }
}

/// Draws a section header line and returns the next y position.
fn section_header(buf: &mut Buffer, inner: Rect, y: u16, text: &str, p: Palette) -> u16 {
    if y >= inner.bottom() {
        return y;
    }
    center_line(
        buf,
        inner,
        y,
        Line::from(Span::styled(
            text,
            Style::default().fg(p.accent).add_modifier(Modifier::BOLD),
        )),
        p.accent,
    );
    y + 1
}


// ---------------------------------------------------------------------------
// High scores
// ---------------------------------------------------------------------------

pub fn draw_scores(frame: &mut Frame, theme: Theme, store: &ScoreStore) {
    let area = frame.area();
    let p = theme.palette();
    let Some(page) = page_for(area) else {
        draw_too_small(frame, theme, area);
        return;
    };

    let buf = frame.buffer_mut();
    draw_shell(buf, area, &page, p);
    let inner = page.inner;

    center_line(
        buf,
        inner,
        inner.y,
        Line::from(Span::styled(
            "🏆  H A L L   O F   F A M E",
            Style::default().add_modifier(Modifier::BOLD),
        )),
        p.accent,
    );
    center_line(
        buf,
        inner,
        inner.y + 1,
        Line::from(Span::styled(
            "SNAKE // 3310 — LOCAL LEADERBOARD",
            Style::default(),
        )),
        p.dim,
    );

    let header_y = inner.y + 3;
    center_line(
        buf,
        inner,
        header_y,
        Line::from(Span::styled(
            "  RANK  PLAYER      SCORE   DIFFICULTY   BOARD    DATE",
            Style::default(),
        )),
        p.dim,
    );

    let max_rows = if page.compact { 6 } else { 10 };
    let start_y = header_y + 1;

    if store.leaderboard.is_empty() {
        center_line(
            buf,
            inner,
            start_y + 3,
            Line::from(Span::styled(
                "NO SCORES YET.",
                Style::default().add_modifier(Modifier::BOLD),
            )),
            p.text,
        );
        center_line(
            buf,
            inner,
            start_y + 4,
            Line::from(Span::styled(
                "GO EAT SOMETHING.",
                Style::default(),
            )),
            p.dim,
        );
    } else {
        for (index, entry) in store.leaderboard.iter().take(max_rows).enumerate() {
            let y = start_y + index as u16;
            if y >= inner.bottom() {
                break;
            }
            let row = format!(
                "  {:>2}   {:<10} {:>6}   {:<9} {:<6} {}",
                index + 1,
                entry.player,
                entry.score,
                entry.difficulty.label(),
                entry.board_size.label(),
                entry.date
            );
            let color = if index == 0 { p.accent } else { p.text };
            buf.set_string(inner.x + 2, y, &row, Style::default().fg(color));
        }
    }

    let best_y = inner.bottom().saturating_sub(5);
    if best_y > inner.y {
        center_line(
            buf,
            inner,
            best_y,
            Line::from(Span::styled("💎  P E R S O N A L   B E S T S", Style::default())),
            p.dim,
        );
        let best_line = format!(
            "EASY {:03}   ·   NORMAL {:03}   ·   HARD {:03}",
            store.best(Difficulty::Easy),
            store.best(Difficulty::Normal),
            store.best(Difficulty::Hard),
        );
        center_line(
            buf,
            inner,
            best_y + 1,
            Line::from(Span::styled(best_line, Style::default())),
            p.text,
        );
    }

    let hint_y = inner.bottom().saturating_sub(1);
    if hint_y > inner.y {
        center_line(
            buf,
            inner,
            hint_y,
            Line::from(Span::styled(
                "[ESC] BACK     [Q] QUIT",
                Style::default(),
            )),
            p.dim,
        );
    }
}

// ---------------------------------------------------------------------------
// Small terminal fallback
// ---------------------------------------------------------------------------

fn draw_too_small(frame: &mut Frame, theme: Theme, area: Rect) {
    let p = theme.palette();
    let buf = frame.buffer_mut();
    paint(buf, area, p.page_bg);

    let lines = vec![
        Line::from(Span::styled(
            "TERMINAL TOO SMALL",
            Style::default()
                .fg(p.bright)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(Span::styled(
            "SNAKE // 3310 needs at least 72 x 24",
            Style::default().fg(p.text),
        )),
        Line::from(Span::styled(
            format!("current size: {} x {}", area.width, area.height),
            Style::default().fg(p.dim),
        )),
        Line::from(""),
        Line::from(Span::styled(
            "RESIZE THE WINDOW TO PLAY",
            Style::default().fg(p.dim),
        )),
    ];
    let height = lines.len() as u16;
    let y = area.y + area.height.saturating_sub(height) / 2;
    Paragraph::new(lines)
        .alignment(Alignment::Center)
        .style(Style::default().bg(p.page_bg))
        .render(Rect::new(area.x, y, area.width, height), buf);
}

// ---------------------------------------------------------------------------
// Logo art
// ---------------------------------------------------------------------------

pub(crate) mod logo {
    pub const LOGO: [&str; 6] = [
        "███╗   ███╗███████╗████████╗ ██████╗ ██████╗  ██████╗ ███████╗",
        "████╗ ████║██╔════╝╚══██╔══╝██╔═══██╗██╔══██╗██╔═══██╗██╔════╝",
        "██╔████╔██║█████╗     ██║   ██║   ██║██████╔╝██║   ██║█████╗  ",
        "██║╚██╔╝██║██╔══╝     ██║   ██║   ██║██╔═══╝ ██║   ██║██╔══╝  ",
        "██║ ╚═╝ ██║███████╗   ██║   ╚██████╔╝██║     ╚██████╔╝███████╗",
        "╚═╝     ╚═╝╚══════╝   ╚═╝    ╚═════╝ ╚═╝     ╚═════╝ ╚══════╝",
    ];
}

// re-export logo for menu
pub(crate) use logo::LOGO;
