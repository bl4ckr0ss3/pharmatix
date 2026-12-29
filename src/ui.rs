use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph, Wrap};

use crate::app::{App, Screen};
use crate::scene3d;

const MINT: Color = Color::Rgb(0, 235, 190);
const SKY: Color = Color::Rgb(120, 205, 255);
const DIM: Color = Color::Rgb(105, 125, 140);
const WARN: Color = Color::Rgb(255, 130, 100);
const TEXT: Color = Color::Rgb(225, 235, 240);
const SEL_BG: Color = Color::Rgb(12, 58, 58);
const TINT: (u8, u8, u8) = (0, 235, 190);

fn title_style() -> Style {
    Style::new().fg(MINT).add_modifier(Modifier::BOLD)
}

fn dim_style() -> Style {
    Style::new().fg(DIM)
}

fn block(title: &str) -> Block<'static> {
    Block::bordered()
        .border_style(dim_style())
        .title(Line::from(format!(" {title} ")).style(title_style()))
}

pub fn draw(frame: &mut Frame, app: &mut App) {
    let chunks = Layout::vertical([
        Constraint::Length(3),
        Constraint::Min(5),
        Constraint::Length(2),
    ])
    .split(frame.area());
    draw_header(frame, app, chunks[0]);
    match app.screen {
        Screen::Search => draw_search(frame, app, chunks[1]),
        Screen::Detail => draw_detail(frame, app, chunks[1]),
        Screen::Interactions => draw_interactions(frame, app, chunks[1]),
        Screen::Help => draw_help(frame, app, chunks[1]),
    }
    draw_footer(frame, app, chunks[2]);
}

fn draw_header(frame: &mut Frame, app: &App, area: Rect) {
    let classes = {
        let mut seen: Vec<&str> = app.drugs.iter().map(|d| d.class_family()).collect();
        seen.sort_unstable();
        seen.dedup();
        seen.len()
    };
    let block = Block::bordered()
        .border_style(dim_style())
        .title(Line::from(" PHARMATIX ").style(title_style()))
        .title(
            Line::from(" ASCII drug repository ")
                .style(dim_style())
                .right_aligned(),
        );
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let stats = Line::from(vec![
        Span::styled("  ", dim_style()),
        Span::styled(format!("{} drugs", app.drugs.len()), Style::new().fg(TEXT)),
        Span::styled("  ·  ", dim_style()),
        Span::styled(format!("{classes} classes"), Style::new().fg(TEXT)),
        Span::styled("  ·  ", dim_style()),
        Span::styled(format!("stack {}", app.stack.len()), Style::new().fg(SKY)),
        Span::styled("  ·  ", dim_style()),
        Span::styled(
            format!(
                "3D {} ({})",
                app.scene.name(),
                if app.scene.auto { "spinning" } else { "paused" }
            ),
            dim_style(),
        ),
    ]);
    frame.render_widget(Paragraph::new(stats), inner);
}

fn draw_footer(frame: &mut Frame, app: &App, area: Rect) {
    let rows = Layout::vertical([Constraint::Length(1), Constraint::Length(1)]).split(area);
    if !app.status.is_empty() {
        frame.render_widget(
            Paragraph::new(Line::from(Span::styled(
                format!(" {}", app.status),
                Style::new().fg(WARN),
            ))),
            rows[0],
        );
    }
    let hints = Line::from(vec![
        Span::styled("  /", title_style()),
        Span::styled(" search  ", dim_style()),
        Span::styled("jk / arrows", title_style()),
        Span::styled(" move  ", dim_style()),
        Span::styled("enter", title_style()),
        Span::styled(" open  ", dim_style()),
        Span::styled("a", title_style()),
        Span::styled(" stack  ", dim_style()),
        Span::styled("i", title_style()),
        Span::styled(" interactions  ", dim_style()),
        Span::styled("m", title_style()),
        Span::styled(" model  ", dim_style()),
        Span::styled("d", title_style()),
        Span::styled(" dots  ", dim_style()),
        Span::styled("r", title_style()),
        Span::styled(" rotate  ", dim_style()),
        Span::styled("?", title_style()),
        Span::styled(" help  ", dim_style()),
        Span::styled("q", title_style()),
        Span::styled(" quit", dim_style()),
    ]);
    frame.render_widget(Paragraph::new(hints), rows[1]);
}

fn scene_panel(frame: &mut Frame, app: &App, area: Rect) {
    let b = block("3D VIEW");
    let inner = b.inner(area);
    frame.render_widget(b, area);
    scene3d::render(frame.buffer_mut(), inner, &app.scene, TINT);
}

fn draw_search(frame: &mut Frame, app: &mut App, area: Rect) {
    let cols =
        Layout::horizontal([Constraint::Percentage(52), Constraint::Percentage(48)]).split(area);
    let right = Layout::vertical([Constraint::Min(6), Constraint::Length(9)]).split(cols[1]);

    let left = Layout::vertical([Constraint::Length(2), Constraint::Min(1)]).split(cols[0]);

    let search_title = if app.editing {
        " SEARCH (typing) "
    } else {
        " SEARCH "
    };
    let search_block = Block::bordered()
        .border_style(if app.editing {
            Style::new().fg(MINT)
        } else {
            dim_style()
        })
        .title(Line::from(search_title).style(title_style()));
    let input_inner = search_block.inner(left[0]);
    frame.render_widget(search_block, left[0]);
    let mut spans = vec![
        Span::styled(" / ", title_style()),
        Span::styled(app.query.clone(), Style::new().fg(TEXT)),
    ];
    if app.editing {
        spans.push(Span::styled("█", Style::new().fg(MINT)));
    }
    frame.render_widget(Paragraph::new(Line::from(spans)), input_inner);

    let list_area = left[1];
    let list_block = block(&format!("RESULTS · {}", app.filtered.len()));
    let inner = list_block.inner(list_area);
    frame.render_widget(list_block, list_area);
    let visible = inner.height as usize;

    if app.filtered.is_empty() {
        frame.render_widget(
            Paragraph::new(Line::from(Span::styled(
                "  no drugs match your query  ",
                dim_style(),
            ))),
            inner,
        );
        return;
    }

    if app.selected < app.list_offset {
        app.list_offset = app.selected;
    }
    if visible > 0 && app.selected >= app.list_offset + visible {
        app.list_offset = app.selected + 1 - visible;
    }

    let mut lines: Vec<Line> = Vec::with_capacity(visible);
    for row in 0..visible {
        let Some(&idx) = app.filtered.get(app.list_offset + row) else {
            break;
        };
        let d = &app.drugs[idx];
        let selected = app.list_offset + row == app.selected;
        let marker = if app.in_stack(idx) { "[a]" } else { "[ ]" };
        let name_style = if selected {
            Style::new().fg(Color::Rgb(10, 20, 20)).bg(MINT).bold()
        } else {
            Style::new().fg(TEXT)
        };
        let meta_style = if selected {
            Style::new().fg(Color::Rgb(10, 30, 30)).bg(MINT)
        } else {
            dim_style()
        };
        let stack_style = if app.in_stack(idx) {
            if selected {
                Style::new().fg(Color::Rgb(10, 20, 20)).bg(MINT).bold()
            } else {
                Style::new().fg(WARN).bold()
            }
        } else if selected {
            Style::new().fg(Color::Rgb(10, 30, 30)).bg(MINT)
        } else {
            dim_style()
        };
        let mut spans = vec![
            Span::styled(format!(" {marker} "), stack_style),
            Span::styled(format!("{:<22.22}", d.name), name_style),
            Span::styled(format!(" {}", d.class_family()), meta_style),
        ];
        if selected {
            spans.insert(0, Span::styled("▌", Style::new().fg(MINT)));
        } else {
            spans.insert(0, Span::raw(" "));
        }
        let mut line = Line::from(spans);
        if selected {
            line = line.style(Style::new().bg(SEL_BG));
        }
        lines.push(line);
    }
    frame.render_widget(Paragraph::new(lines), inner);

    scene_panel(frame, app, right[0]);
    draw_selected_info(frame, app, right[1]);
}

fn draw_selected_info(frame: &mut Frame, app: &App, area: Rect) {
    let b = block("SELECTED");
    let inner = b.inner(area);
    frame.render_widget(b, area);
    let Some(d) = app.current() else {
        return;
    };
    let mut lines = vec![
        Line::from(Span::styled(d.name.clone(), Style::new().fg(MINT).bold())),
        Line::from(Span::styled(d.class.clone(), Style::new().fg(SKY))),
        Line::from(vec![
            Span::styled("routes  ", dim_style()),
            Span::styled(d.routes.join(", "), Style::new().fg(TEXT)),
        ]),
        Line::from(vec![
            Span::styled("stack   ", dim_style()),
            Span::styled(
                if app.in_stack(app.current_idx().unwrap_or(usize::MAX)) {
                    "in stack (press a to remove)"
                } else {
                    "not in stack (press a to add)"
                },
                Style::new().fg(if app.in_stack(app.current_idx().unwrap_or(usize::MAX)) {
                    WARN
                } else {
                    DIM
                }),
            ),
        ]),
        Line::from(vec![
            Span::styled("use     ", dim_style()),
            Span::styled(
                d.indications.first().cloned().unwrap_or_default(),
                Style::new().fg(TEXT),
            ),
        ]),
    ];
    if app.stack.len() > 1 {
        lines.push(Line::from(Span::styled(
            format!("press i to check {} stacked drugs", app.stack.len()),
            Style::new().fg(SKY),
        )));
    }
    frame.render_widget(Paragraph::new(lines), inner);
}

fn section(title: &str) -> Line<'static> {
    Line::from(Span::styled(
        format!("── {title} "),
        Style::new().fg(MINT).bold(),
    ))
}

fn bullet_list(label: &str, items: &[String]) -> Vec<Line<'static>> {
    let mut out = Vec::new();
    out.push(section(label));
    for it in items {
        out.push(Line::from(vec![
            Span::styled("  · ", dim_style()),
            Span::styled(it.clone(), Style::new().fg(TEXT)),
        ]));
    }
    out.push(Line::from(""));
    out
}

fn detail_lines(app: &App) -> Vec<Line<'static>> {
    let Some(d) = app.current() else {
        return vec![Line::from(Span::styled("no drug selected", dim_style()))];
    };
    let mut lines = vec![
        Line::from(vec![
            Span::styled(d.name.clone(), Style::new().fg(MINT).bold()),
            Span::styled(format!("  ({})", d.id), dim_style()),
        ]),
        Line::from(vec![
            Span::styled("generic      ", dim_style()),
            Span::styled(d.generic.clone(), Style::new().fg(TEXT)),
        ]),
        Line::from(vec![
            Span::styled("class        ", dim_style()),
            Span::styled(d.class.clone(), Style::new().fg(SKY)),
        ]),
        Line::from(vec![
            Span::styled("routes       ", dim_style()),
            Span::styled(d.routes.join(", "), Style::new().fg(TEXT)),
        ]),
        Line::from(vec![
            Span::styled("brands       ", dim_style()),
            Span::styled(d.brands.join(", "), Style::new().fg(TEXT)),
        ]),
        Line::from(""),
    ];
    lines.extend(bullet_list("INDICATIONS", &d.indications));
    lines.push(section("DOSAGE"));
    lines.push(Line::from(Span::styled(
        format!("  {}", d.dosage),
        Style::new().fg(TEXT),
    )));
    lines.push(Line::from(""));
    lines.extend(bullet_list("SIDE EFFECTS", &d.side_effects));
    lines.extend(bullet_list("CONTRAINDICATIONS", &d.contraindications));
    lines.extend(bullet_list("INTERACTIONS", &d.interactions));
    lines.push(section("PREGNANCY"));
    lines.push(Line::from(Span::styled(
        format!("  {}", d.pregnancy),
        Style::new().fg(TEXT),
    )));
    lines
}

fn draw_detail(frame: &mut Frame, app: &mut App, area: Rect) {
    let cols =
        Layout::horizontal([Constraint::Percentage(60), Constraint::Percentage(40)]).split(area);
    let right = Layout::vertical([Constraint::Min(6), Constraint::Length(10)]).split(cols[1]);

    let b = block("DRUG MONOGRAPH · ↑↓ / jk scroll · esc back");
    let inner = b.inner(cols[0]);
    frame.render_widget(b, cols[0]);
    let lines = detail_lines(app);
    let max_scroll = lines.len().saturating_sub(inner.height as usize) as u16;
    if app.detail_scroll > max_scroll {
        app.detail_scroll = max_scroll;
    }
    frame.render_widget(
        Paragraph::new(lines)
            .wrap(Wrap { trim: false })
            .scroll((app.detail_scroll, 0)),
        inner,
    );

    scene_panel(frame, app, right[0]);
    draw_selected_info(frame, app, right[1]);
}

fn draw_interactions(frame: &mut Frame, app: &mut App, area: Rect) {
    let cols =
        Layout::horizontal([Constraint::Percentage(56), Constraint::Percentage(44)]).split(area);
    let right = Layout::vertical([Constraint::Min(6), Constraint::Length(12)]).split(cols[1]);

    let b = block("INTERACTION CHECK · esc back · c clear stack");
    let inner = b.inner(cols[0]);
    frame.render_widget(b, cols[0]);

    let mut lines: Vec<Line> = Vec::new();
    lines.push(section("STACK"));
    if app.stack.is_empty() {
        lines.push(Line::from(Span::styled("  (empty)", dim_style())));
    }
    for &i in &app.stack {
        lines.push(Line::from(vec![
            Span::styled("  · ", dim_style()),
            Span::styled(app.drugs[i].name.clone(), Style::new().fg(TEXT)),
            Span::styled(format!("  {}", app.drugs[i].class_family()), dim_style()),
        ]));
    }
    lines.push(Line::from(""));
    lines.push(section("POTENTIAL INTERACTIONS"));
    if app.pairs.is_empty() {
        lines.push(Line::from(Span::styled(
            "  none found between the stacked drugs",
            Style::new().fg(MINT),
        )));
    }
    for p in &app.pairs {
        lines.push(Line::from(vec![
            Span::styled("  ! ", Style::new().fg(WARN).bold()),
            Span::styled(app.drugs[p.a].name.clone(), Style::new().fg(TEXT).bold()),
            Span::styled("  <->  ", dim_style()),
            Span::styled(app.drugs[p.b].name.clone(), Style::new().fg(TEXT).bold()),
            Span::styled(format!("   ({})", p.label), Style::new().fg(SKY)),
        ]));
        lines.push(Line::from(""));
    }
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "  informational only - confirm against current prescribing data",
        dim_style(),
    )));
    let max_scroll = lines.len().saturating_sub(inner.height as usize) as u16;
    if app.inter_scroll > max_scroll {
        app.inter_scroll = max_scroll;
    }
    frame.render_widget(
        Paragraph::new(lines)
            .wrap(Wrap { trim: false })
            .scroll((app.inter_scroll, 0)),
        inner,
    );

    scene_panel(frame, app, right[0]);

    let sb = block("STACKED");
    let sinner = sb.inner(right[1]);
    frame.render_widget(sb, right[1]);
    let mut slines: Vec<Line> = Vec::new();
    if app.stack.is_empty() {
        slines.push(Line::from(Span::styled("  nothing stacked", dim_style())));
    }
    for &i in &app.stack {
        let d = &app.drugs[i];
        slines.push(Line::from(Span::styled(
            format!("  {} ", d.name),
            Style::new().fg(MINT).bold(),
        )));
        slines.push(Line::from(Span::styled(
            format!("     {}", d.class_family()),
            dim_style(),
        )));
    }
    frame.render_widget(Paragraph::new(slines), sinner);
}

fn draw_help(frame: &mut Frame, app: &App, area: Rect) {
    let cols =
        Layout::horizontal([Constraint::Percentage(58), Constraint::Percentage(42)]).split(area);
    let b = block("HELP · press any key to close");
    let inner = b.inner(cols[0]);
    frame.render_widget(b, cols[0]);

    let rows: [(&str, &str); 14] = [
        ("/", "type to filter drugs (name, class, indication, brand)"),
        ("j / k, arrows", "move through results"),
        ("enter", "open the drug monograph"),
        (
            "a or space",
            "add / remove the drug from the interaction stack",
        ),
        ("i", "check interactions between stacked drugs (needs 2+)"),
        ("x", "clear the stack"),
        (
            "m",
            "cycle the 3D ASCII model (capsule, benzene, helix, atom)",
        ),
        ("r", "pause / resume the 3D rotation"),
        (
            "d",
            "toggle render style: braille halftone dots / ASCII ramp",
        ),
        ("esc", "go back / leave search input"),
        ("q", "clear search, or quit when search is empty"),
        ("ctrl+c", "quit immediately"),
        ("?", "toggle this help"),
        ("", ""),
    ];

    let mut lines = Vec::new();
    for (key, desc) in rows {
        if key.is_empty() {
            lines.push(Line::from(""));
            continue;
        }
        lines.push(Line::from(vec![
            Span::styled(format!("  {key:<14}"), Style::new().fg(MINT).bold()),
            Span::styled(desc.to_string(), Style::new().fg(TEXT)),
        ]));
    }
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "  Pharmatix is educational only and not medical advice. Always verify",
        dim_style(),
    )));
    lines.push(Line::from(Span::styled(
        "  dosing and interactions against current prescribing information.",
        dim_style(),
    )));
    frame.render_widget(Paragraph::new(lines), inner);

    scene_panel(frame, app, cols[1]);
}
