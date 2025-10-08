use std::{cmp, io};
use chrono::{Local, NaiveDate, NaiveDateTime, Datelike, Duration, Weekday, Timelike};
use crossterm::event::{self, Event, KeyCode};
use ratatui::{
    backend::Backend,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Span, Spans, Text},
    widgets::{Block, Borders, Clear, Gauge, Paragraph, Row, Table, Wrap},
    Terminal,
};

use crate::app::App;
use crate::timetable::{is_course_ongoing, parse_course_datetime, CourseAction};
use std::fs;
use std::path::PathBuf;
use dirs;


struct LoweredFields {
    class_type: String,
    name: String,
    dept: String,
    abbr: String,
    year: String,
    semester: String,
    date: String,
    time_from: String,
    time_to: String,
    place: String,
    room: String,
    day: String,
    week_type: String,
    week_from: String,
    week_to: String,
    note: String,
    contact: String,
    statut: String,
    teacher_id: String,
}

impl LoweredFields {
    fn new(course: &CourseAction) -> Self {
        Self {
            class_type: course.class_type.as_deref().unwrap_or("").to_lowercase(),
            name: course.name.as_deref().unwrap_or("").to_lowercase(),
            dept: course.dept.as_deref().unwrap_or("").to_lowercase(),
            abbr: course.abbr.as_deref().unwrap_or("").to_lowercase(),
            year: course.year.as_deref().unwrap_or("").to_lowercase(),
            semester: course.semester.as_deref().unwrap_or("").to_lowercase(),
            date: course.date.as_deref().unwrap_or("").to_lowercase(),
            time_from: course.timeFrom.as_deref().unwrap_or("").to_lowercase(),
            time_to: course.timeTo.as_deref().unwrap_or("").to_lowercase(),
            place: course.place.as_deref().unwrap_or("").to_lowercase(),
            room: course.room.as_deref().unwrap_or("").to_lowercase(),
            day: course.day.as_deref().unwrap_or("").to_lowercase(),
            week_type: course.weekType.as_deref().unwrap_or("").to_lowercase(),
            week_from: course.weekFrom.map_or(String::new(), |v| v.to_string()),
            week_to: course.weekTo.map_or(String::new(), |v| v.to_string()),
            note: course.note.as_deref().unwrap_or("").to_lowercase(),
            contact: course.contact.as_deref().unwrap_or("").to_lowercase(),
            statut: course.statut.as_deref().unwrap_or("").to_lowercase(),
            teacher_id: course.teachingTeacherStagId.map_or(String::new(), |v| v.to_string()),
        }
    }

    
    fn contains_any(&self, q: &str) -> bool {
        self.name.contains(q)
            || self.dept.contains(q)
            || self.abbr.contains(q)
            || self.year.contains(q)
            || self.semester.contains(q)
            || self.date.contains(q)
            || self.time_from.contains(q)
            || self.time_to.contains(q)
            || self.place.contains(q)
            || self.room.contains(q)
            || self.class_type.contains(q)
            || self.day.contains(q)
            || self.week_type.contains(q)
            || self.week_from.contains(q)
            || self.week_to.contains(q)
            || self.note.contains(q)
            || self.contact.contains(q)
            || self.statut.contains(q)
            || self.teacher_id.contains(q)
    }
}

pub fn run_app<B: Backend>(terminal: &mut Terminal<B>, app: &mut App) -> io::Result<()> {
    loop {
        let now = Local::now().naive_local();

        
        let mut displayed: Vec<&CourseAction> = app
            .courses
            .iter()
            .filter(|&course| course.id.map_or(true, |id| !app.ignored_ids.contains(&id)))
            .copied()
            .collect();

        
        if let Some(ref query) = app.search_query {
            if !query.is_empty() {
                let q_lower = query.to_lowercase();
                let mut parts = q_lower.splitn(2, ':');
                let (field, q_part) = if let (Some(field), Some(q_part)) = (parts.next(), parts.next()) {
                    (field, q_part)
                } else {
                    ("", q_lower.as_str())
                };

                displayed.retain(|course| {
                    
                    let lf = LoweredFields::new(course);

                    match field {
                        "type" => lf.class_type.contains(q_part),
                        "name" => lf.name.contains(q_part),
                        "dept" => lf.dept.contains(q_part),
                        "abbr" => lf.abbr.contains(q_part),
                        "year" => lf.year.contains(q_part),
                        "semester" => lf.semester.contains(q_part),
                        "date" => lf.date.contains(q_part),
                        "timefrom" => lf.time_from.contains(q_part),
                        "timeto" => lf.time_to.contains(q_part),
                        "place" => lf.place.contains(q_part),
                        "room" => lf.room.contains(q_part),
                        "day" => lf.day.contains(q_part),
                        "weektype" => lf.week_type.contains(q_part),
                        "weekfrom" => lf.week_from.contains(q_part),
                        "weekto" => lf.week_to.contains(q_part),
                        "note" => lf.note.contains(q_part),
                        "contact" => lf.contact.contains(q_part),
                        "statut" => lf.statut.contains(q_part),
                        "teacherid" => lf.teacher_id.contains(q_part),
                        
                        _ => lf.contains_any(q_part),
                    }
                });
            }
        }

        
        if app.selected.is_none() {
            if let Some(up_idx) = app.upcoming_index() {
                app.scroll_offset = up_idx;
            }
        } else if let Some(sel) = app.selected {
            
            if let Some(up_idx) = app.upcoming_index() {
                if sel == up_idx {
                    app.scroll_offset = sel;
                }
            }
        }

        
        
        let filtered_displayed: Vec<&CourseAction> = displayed
            .iter()
            .filter(|&&course| {
                if let Some((_, end_time)) = parse_course_datetime(course) {
                    
                    end_time >= now
                } else {
                    
                    true
                }
            })
            .copied()
            .collect();

        
        
        let final_displayed = if !filtered_displayed.is_empty() {
            filtered_displayed.as_slice()
        } else {
            displayed.as_slice()
        };

        
        if app.scroll_offset >= final_displayed.len() {
            if final_displayed.is_empty() {
                app.scroll_offset = 0;
            } else {
                app.scroll_offset = final_displayed.len().saturating_sub(1);
            }
        }

        terminal.draw(|f| {
            let size = f.size();
            if size.width < 91 || size.height < 18 {
                let warning_text = format!(
                    "Terminal size too small.\n\
                    Minimum required size is 98x19.\n\
                    Current size is {}x{}.",
                    size.width, size.height
                );
                let warning_paragraph = Paragraph::new(warning_text)
                    .block(Block::default().borders(Borders::ALL).title("Warning"))
                    .alignment(Alignment::Center);
                f.render_widget(Clear, size);
                f.render_widget(warning_paragraph, size);
                return 
            }

            let main_chunks = if app.search_mode {
                Layout::default()
                    .direction(Direction::Vertical)
                    .constraints(
                        [
                            Constraint::Length(3), 
                            Constraint::Min(0),    
                            Constraint::Length(3), 
                        ]
                        .as_ref(),
                    )
                    .split(size)
            } else {
                Layout::default()
                    .direction(Direction::Vertical)
                    .constraints([Constraint::Length(3), Constraint::Min(0)].as_ref())
                    .split(size)
            };

            // Visual mode minimum size guard
            if app.visual_mode && size.height < 39 {
                let warning_text = format!(
                    "Terminal size too small for visual mode.\nMinimum required height is 38.\nCurrent size is {}x{}.\nPress [q] or Backspace to go back.",
                    size.width, size.height
                );
                let warning_paragraph = Paragraph::new(warning_text)
                    .block(Block::default().borders(Borders::ALL).title("Warning"))
                    .alignment(Alignment::Center);
                f.render_widget(Clear, size);
                f.render_widget(warning_paragraph, size);
                return
            }

            
            let (status_text, gauge_data) = build_status_msg(&displayed, now);
            let status_paragraph = Paragraph::new(status_text)
                .block(Block::default().borders(Borders::ALL).title("Status"))
                .alignment(Alignment::Center)
                .wrap(Wrap { trim: true });
            f.render_widget(status_paragraph, main_chunks[0]);

            if let Some((progress, label)) = gauge_data {
                if progress > 0.0 {
                    let gauge = Gauge::default()
                        .block(Block::default())
                        .gauge_style(Style::default().fg(Color::Green))
                        .ratio(progress)
                        .label(label);
                    let gauge_area = Rect {
                        x: main_chunks[0].x + 2,
                        y: main_chunks[0].y + 2,
                        width: main_chunks[0].width.saturating_sub(4),
                        height: 1,
                    };
                    f.render_widget(gauge, gauge_area);
                }
            }

            
            // Compute next_index once for use in row styling and details
            let next_course = final_displayed
                .iter()
                .filter(|course| {
                    if let Some((start, _)) = parse_course_datetime(course) {
                        start > now
                    } else {
                        false
                    }
                })
                .min_by_key(|course| parse_course_datetime(course).unwrap().0);

            let next_index = next_course
                .and_then(|nc| final_displayed.iter().position(|c| c.id == nc.id));

            let table_area = main_chunks[1];
            if app.visual_mode {
                draw_week_grid(f, table_area, app);
            } else {
            let visible_count_table = cmp::max((table_area.height as usize).saturating_sub(3), 1);
            let end = cmp::min(app.scroll_offset + visible_count_table, final_displayed.len());

            let visible_slice = if !final_displayed.is_empty() {
                &final_displayed[app.scroll_offset..end]
            } else {
                &[]
            };

            let rows: Vec<Row> = visible_slice
                .iter()
                .enumerate()
                .map(|(i, course)| {
                    let idx = app.scroll_offset + i;
                    let mut row = build_table_row(course, i, visible_slice, idx, next_index, app, now);
                    if let Some(selected) = app.selected {
                        if selected == idx {
                            row = row
                                .style(Style::default().add_modifier(Modifier::BOLD))
                                .style(Style::default().add_modifier(Modifier::BOLD));
                        }
                    }
                    row
                })
                .collect();

            let table = Table::new(rows)
                .header(
                    Row::new(vec![
                        "Indicator",
                        "Day",
                        "Date",
                        "Time",
                        "Type",
                        "Course",
                        "Place",
                        "Room",
                    ])
                    .style(Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
                )
                .block(Block::default().borders(Borders::ALL).title("Upcoming Classes"))
                .widths(&[
                    Constraint::Length(10),
                    Constraint::Length(5),
                    Constraint::Length(12),
                    Constraint::Length(16),
                    Constraint::Length(6),
                    Constraint::Percentage(25),
                    Constraint::Length(6),
                    Constraint::Length(8),
                ]);
            f.render_widget(table, table_area);
            }

            
            let last_update_text = if let Some(last_update) = app.last_update {
                format!("{}", last_update.format("%Y-%m-%d %H:%M:%S"))
            } else {
                "N/A".to_string()
            };
            let last_update_block = Block::default().borders(Borders::ALL).title("Last [s]ync");
            let last_update_area = Rect {
                x: size.width.saturating_sub(23),
                y: 0,
                width: 23,
                height: 3,
            };
            let last_update_paragraph = Paragraph::new(last_update_text)
                .block(last_update_block)
                .alignment(Alignment::Center);
            f.render_widget(last_update_paragraph, last_update_area);

            
            let help_label = "[h]elp";
            let help_area = Rect {
                x: size.width.saturating_sub(help_label.len() as u16 + 2),
                y: if app.search_mode {
                    size.height.saturating_sub(9)
                } else {
                    size.height.saturating_sub(6)
                },
                width: help_label.len() as u16 + 2,
                height: 3,
            };
            if !app.visual_mode {
            let help_paragraph = Paragraph::new(help_label)
                .block(Block::default().borders(Borders::ALL))
                .alignment(Alignment::Center);
            f.render_widget(Clear, help_area);
            f.render_widget(help_paragraph, help_area);
            }

            let ignored_count_label = format!("[i]gnored: {}", app.ignored_ids.len());
            let ignored_count_area = Rect {
                x: size.width.saturating_sub(ignored_count_label.len() as u16 + 2),
                y: if app.search_mode {
                    size.height.saturating_sub(6)
                } else {
                    size.height.saturating_sub(3)
                },
                width: ignored_count_label.len() as u16 + 2,
                height: 3,
            };
            let ignored_count_paragraph = Paragraph::new(ignored_count_label)
                .block(Block::default().borders(Borders::ALL))
                .alignment(Alignment::Center);
            f.render_widget(Clear, ignored_count_area);
            f.render_widget(ignored_count_paragraph, ignored_count_area);

            if app.offline_mode {
                let offline_label = "Offline";
                let offline_area = Rect {
                    x: 0,
                    y: size.height.saturating_sub(3),
                    width: offline_label.len() as u16 + 2,
                    height: 3,
                };
                let offline_paragraph = Paragraph::new(offline_label)
                    .block(Block::default().borders(Borders::ALL))
                    .alignment(Alignment::Center)
                    .style(Style::default().fg(Color::Yellow));
                f.render_widget(Clear, offline_area);
                f.render_widget(offline_paragraph, offline_area);
            }

            
            let time_str = Local::now().format("%H:%M:%S").to_string();
            let time_block = Block::default().borders(Borders::ALL).title("[t]ime");
            let time_paragraph = Paragraph::new(time_str)
                .block(time_block)
                .alignment(Alignment::Center);
            let time_y = if app.search_mode {
                size.height - 6
            } else {
                size.height - 3
            };
            let clear_rect = Rect {
                x: size.width / 2 - 11,
                y: time_y,
                width: 22,
                height: 2,
            };
            f.render_widget(Clear, clear_rect);
            f.render_widget(time_paragraph, Rect {
                x: size.width / 2 - 10,
                y: time_y,
                width: 20,
                height: 3,
            });

            
            if app.search_mode && !app.visual_mode {
                let search_text = format!("/{}", app.search_query.as_deref().unwrap_or(""));
                let search_block = Block::default().borders(Borders::ALL).title("Search");
                let search_paragraph = Paragraph::new(search_text)
                    .block(search_block)
                    .alignment(Alignment::Left);
                f.render_widget(search_paragraph, main_chunks[2]);

                let label_text = "\"day:po\"";
                let label_area = Rect {
                    x: main_chunks[2].x + main_chunks[2].width.saturating_sub(label_text.len() as u16 + 2),
                    y: main_chunks[2].y,
                    width: label_text.len() as u16 + 2,
                    height: 3,
                };
                let label_block = Block::default().borders(Borders::ALL).title("Hint");
                let label_paragraph = Paragraph::new(label_text)
                    .block(label_block)
                    .alignment(Alignment::Center);
                f.render_widget(label_paragraph, label_area);
            }

            
            if app.show_clock {
                f.render_widget(Clear, size);
                let time_str = Local::now().format("%H:%M:%S").to_string();
                let ascii_digits = vec![
                    // 0
                    "  0000  \n 00  00 \n00    00\n00    00\n00    00\n 00  00 \n  0000  ",
                    // 1
                    "   11   \n  111   \n   11   \n   11   \n   11   \n   11   \n  1111  ",
                    // 2
                    "  2222  \n 22  22 \n     22 \n   222  \n  22    \n  22    \n 222222 ",
                    // 3
                    "  3333  \n33   33 \n     33 \n   333  \n     33 \n33   33 \n  3333  ",
                    // 4
                    "   44   \n  444   \n 44 4   \n44  4   \n4444444 \n    4   \n    4   ",
                    // 5
                    "5555555 \n55      \n55555   \n     55 \n     55 \n55   55 \n 5555   ",
                    // 6
                    "  6666  \n 66     \n66      \n666666  \n66   66 \n66   66 \n  6666  ",
                    // 7
                    "7777777 \n     77 \n    77  \n   77   \n  77    \n 77     \n 77     ",
                    // 8
                    "  8888  \n88   88 \n88   88 \n  8888  \n88   88 \n88   88 \n  8888  ",
                    // 9
                    "  9999  \n99   99 \n99   99 \n  99999 \n     99 \n    99  \n  999   ",
                    // colon
                    "        \n   ::   \n   ::   \n        \n   ::   \n   ::   \n        ",
                ];

                let mut ascii_time = String::new();
                for line in 0..7 {
                    for ch in time_str.chars() {
                        let digit = match ch {
                            '0' => &ascii_digits[0],
                            '1' => &ascii_digits[1],
                            '2' => &ascii_digits[2],
                            '3' => &ascii_digits[3],
                            '4' => &ascii_digits[4],
                            '5' => &ascii_digits[5],
                            '6' => &ascii_digits[6],
                            '7' => &ascii_digits[7],
                            '8' => &ascii_digits[8],
                            '9' => &ascii_digits[9],
                            ':' => &ascii_digits[10],
                            _ => "",
                        };
                        let digit_lines: Vec<&str> = digit.split('\n').collect();
                        ascii_time.push_str(digit_lines[line]);
                        ascii_time.push(' ');
                    }
                    ascii_time.push('\n');
                }

                let time_block = Block::default().borders(Borders::ALL).title("Current Time");
                let time_paragraph = Paragraph::new(ascii_time)
                    .block(time_block)
                    .alignment(Alignment::Center)
                    .style(
                        Style::default()
                            .add_modifier(Modifier::BOLD)
                            .fg(Color::Yellow)
                            .add_modifier(Modifier::ITALIC),
                    );
                let centered_area = Rect {
                    x: 0,
                    y: size.height / 2 - 4,
                    width: size.width,
                    height: 9,
                };
                f.render_widget(time_paragraph, centered_area);

                // Minimal status line below the clock: Ongoing/Next (reuse same logic as status bar)
                let mut status_line = String::new();
                if let Some(course) = displayed.iter().find(|&&c| is_course_ongoing(c, now)) {
                    if let Some((_, end)) = parse_course_datetime(*course) {
                        let diff = end - now;
                        status_line = format!(
                            "Ongoing: {}, {}h {}m {}s left",
                            course.name.as_deref().unwrap_or("N/A"),
                            diff.num_hours(),
                            diff.num_minutes() % 60,
                            diff.num_seconds() % 60
                        );
                    } else {
                        status_line = format!("Ongoing: {}", course.name.as_deref().unwrap_or("N/A"));
                    }
                } else {
                    let next_course = displayed
                        .iter()
                        .filter(|c| {
                            if let Some((start, _)) = parse_course_datetime(c) { start > now } else { false }
                        })
                        .min_by_key(|c| parse_course_datetime(c).unwrap().0);
                    if let Some(course) = next_course {
                        if let Some((start, _)) = parse_course_datetime(course) {
                            let diff = start - now;
                            status_line = format!(
                                "Next class: {} in {}h {}m {}s",
                                course.name.as_deref().unwrap_or("N/A"),
                                diff.num_hours(),
                                diff.num_minutes() % 60,
                                diff.num_seconds() % 60
                            );
                        }
                    }
                }

                if !status_line.is_empty() {
                    let status_area = Rect {
                        x: 0,
                        y: (centered_area.y + centered_area.height).min(size.height.saturating_sub(2)),
                        width: size.width,
                        height: 2,
                    };
                    let status_para = Paragraph::new(status_line)
                        .alignment(Alignment::Center)
                        .style(Style::default().fg(Color::White));
                    f.render_widget(status_para, status_area);
                }
            }

            
            if app.ignore_overlay_active {
                draw_ignore_overlay(f, size, app);
            }

            
            if app.show_details {
                if let Some(selected) = app.selected {
                    if let Some(course) = final_displayed.get(selected) {
                        draw_course_details(f, size, course, selected, next_index, now, app);
                    }
                }
            }

            
			if app.show_help && !app.visual_mode {
                let help_text = r#"[Home/End]: Jump to first/last item
[Up/Down][j/k]: Move selection
[Left/Right][h/l]: Prev/Next
[Enter][l]: Show details
[s]: Sync the timetable
[i]: Toggle ignore menu
[Backspace][q]: Go back
[v]: Toggle visual mode
[/]: Start search
[t]: Toggle clock
[h]: Toggle help
[q]: Quit"#;

                let s = Rect {
                    x: (size.width / 2).saturating_sub(25),
                    y: (size.height.saturating_sub(15)) / 2,
                    width: 50,
                    height: 18,
                };

                let overlay_area = center_rect(80, 80, s);
                f.render_widget(Clear, overlay_area);
                let bg_block = Block::default().style(Style::default().bg(Color::Black));
                f.render_widget(bg_block, overlay_area);

                let overlay = Paragraph::new(help_text)
                    .block(
                        Block::default()
                            .borders(Borders::ALL)
                            .title("Help")
                            .style(Style::default().bg(Color::Black).fg(Color::White)),
                    )
                    .alignment(Alignment::Center);
                f.render_widget(overlay, overlay_area);

                let additional_text = "www.github.com/PavelFalta";
                let additional_area = Rect {
                    x: 0,
                    y: size.height.saturating_sub(3),
                    width: additional_text.len() as u16 + 2,
                    height: 3,
                };
                let additional_paragraph = Paragraph::new(additional_text)
                    .block(Block::default().borders(Borders::ALL).title(":)"))
                    .alignment(Alignment::Left);
                f.render_widget(additional_paragraph, additional_area);
            }
        })?;

        
        if event::poll(std::time::Duration::from_millis(200))? {
            if let Event::Key(key) = event::read()? {
                
				if app.show_help && !app.visual_mode {
                    match key.code {
                        KeyCode::Backspace | KeyCode::Char('h') => {
                            app.show_help = false;
                        }
						KeyCode::Char('q') => { app.show_help = false; }
                        _ => {}
                    }
                    continue;
                }

                
				if app.show_clock {
                    match key.code {
                        KeyCode::Char('t') | KeyCode::Backspace | KeyCode::Char('h') => {
                            app.show_clock = false;
                        }
						KeyCode::Char('q') => { app.show_clock = false; }
                        _ => {}
                    }
                    continue;
                }

                
				if app.show_details {
                    match key.code {
                        KeyCode::Enter | KeyCode::Backspace | KeyCode::Char('h') => {
                            app.show_details = false;
                        }
                        KeyCode::Up | KeyCode::Char('k') => {
                            if app.details_scroll_index > 0 {
                                app.details_scroll_index -= 1;
                            }
                        }
                        KeyCode::Down | KeyCode::Char('j') => {
                            app.details_scroll_index += 1;
                        }
						KeyCode::Char('q') => { app.show_details = false; }
                        _ => {}
                    }
                    continue;
                }

                
				if app.search_mode {
                    match key.code {
                        KeyCode::Backspace => {
                            if let Some(ref mut query) = app.search_query {
                                if query.is_empty() {
                                    app.search_mode = false;
                                } else {
                                    query.pop();
                                }
                            }
                        }
						KeyCode::Char('q') => { app.search_mode = false; app.search_query = None; }
                        KeyCode::Esc => {
                            app.search_mode = false;
                            app.search_query = None;
                        }
                        KeyCode::Enter => {
                            
                            app.search_mode = false;
                        }
                        KeyCode::Char(c) => {
                            if let Some(ref mut query) = app.search_query {
                                query.push(c);
                            }
                        }
                        _ => {}
                    }
                    continue;
                }

                
				if app.ignore_overlay_active {
                    match key.code {
                        KeyCode::Backspace | KeyCode::Char('i') | KeyCode::Char('h') => {
                            app.ignore_overlay_active = false;
                        }
                        KeyCode::Up | KeyCode::Char('k') => {
                            if app.ignore_overlay_index > 0 {
                                app.ignore_overlay_index -= 1;
                            }
                        }
                        KeyCode::Down | KeyCode::Char('j') => {
                            if !app.unique_courses.is_empty() {
                                app.ignore_overlay_index = cmp::min(
                                    app.ignore_overlay_index + 1,
                                    app.unique_courses.len().saturating_sub(1),
                                );
                            }
                        }
                        KeyCode::Home => {
                            app.ignore_overlay_index = 0;
                        }
                        KeyCode::End => {
                            if !app.unique_courses.is_empty() {
                                app.ignore_overlay_index =
                                    app.unique_courses.len().saturating_sub(1);
                            }
                        }
                        KeyCode::Enter => {
                            if let Some(course) = app.unique_courses.get(app.ignore_overlay_index) {
                                if let Some(id) = course.id {
                                    app.toggle_ignore(id);
                                }
                            }
                        }
                        KeyCode::Char('c') => {
                            app.ignored_ids.clear();
                        }
						KeyCode::Char('q') => { app.ignore_overlay_active = false; }
                        _ => {}
                    }
                    continue;
                }

                
				match key.code {
					KeyCode::Char('q') => {
						if app.visual_mode { app.visual_mode = false; continue; }
						if app.show_help { app.show_help = false; continue; }
						if app.show_clock { app.show_clock = false; continue; }
						if app.show_details { app.show_details = false; continue; }
						if app.ignore_overlay_active { app.ignore_overlay_active = false; continue; }
						if app.search_mode { app.search_mode = false; app.search_query = None; continue; }
						break
					},
                    // throw a special key to the event loop to force a refresh
                    KeyCode::Char('s') => {
                        return Err(io::Error::new(io::ErrorKind::Interrupted, "forced refresh"));
                    }
                    KeyCode::Char('v') => {
                        app.visual_mode = !app.visual_mode;
                    }
                    KeyCode::Left => {
                        if app.visual_mode { app.week_offset -= 1; }
                    }
                    KeyCode::Right => {
                        if app.visual_mode { app.week_offset += 1; }
                    }
                    KeyCode::Char('h') => {
                        if app.visual_mode 
                        { app.week_offset -= 1; }
                        else { app.show_help = true; }
                    }
                    KeyCode::Char('l') => {
                        if app.visual_mode { app.week_offset += 1; }
                    }
                    KeyCode::Enter | KeyCode::Char('l') => {
                        
                        if app.selected.is_none() && !app.visual_mode {
                            app.selected = Some(app.scroll_offset);
                        }
                        app.show_details = true;
                    }
                    KeyCode::Char('t') => {
                        app.show_clock = !app.show_clock;
                    }
                    KeyCode::Char('i') => {
                        app.ignore_overlay_active = !app.ignore_overlay_active;
                    }
                    KeyCode::Char('/') => {
                        if !app.visual_mode {
                            app.search_mode = true;
                            if app.search_query.is_none() {
                                app.search_query = Some(String::new());
                            }
                        }
                    }
                    KeyCode::Down | KeyCode::Char('j') => {
                        let current = app
                            .selected
                            .or(app.last_selected)
                            .or(app.upcoming_index())
                            .unwrap_or(0);
                    
                        let max_index = if !filtered_displayed.is_empty() {
                            filtered_displayed.len().saturating_sub(1)
                        } else {
                            displayed.len().saturating_sub(1)
                        };
                    
                        let new_selected = cmp::min(current + 1, max_index);
                        app.selected = Some(new_selected);
                        app.last_selected = Some(new_selected);
                    
                        // Total items in the list:
                        let total = if !filtered_displayed.is_empty() {
                            filtered_displayed.len()
                        } else {
                            displayed.len()
                        };
                    
                        // Calculate how many rows are visible.
                        // Adjust the constant (here 6) based on your layout (e.g. borders, headers, etc.)
                        let visible_count = cmp::max((terminal.size()?.height as usize).saturating_sub(6), 1);
                        let half_visible = visible_count / 2;
                    
                        // Set the scroll offset so the new_selected item stays centered when possible.
                        if total > visible_count && new_selected >= half_visible {
                            app.scroll_offset = cmp::min(new_selected - half_visible, total - visible_count);
                        } else {
                            app.scroll_offset = 0;
                        }
                    }
                    KeyCode::Up | KeyCode::Char('k') => {
                        let current = app
                            .selected
                            .or(app.last_selected)
                            .or(app.upcoming_index())
                            .unwrap_or(0);
                    
                        let new_selected = current.saturating_sub(1);
                        app.selected = Some(new_selected);
                        app.last_selected = Some(new_selected);
                    
                        let total = if !filtered_displayed.is_empty() {
                            filtered_displayed.len()
                        } else {
                            displayed.len()
                        };
                    
                        let visible_count = cmp::max((terminal.size()?.height as usize).saturating_sub(6), 1);
                        let half_visible = visible_count / 2;
                    
                        if total > visible_count && new_selected >= half_visible {
                            app.scroll_offset = cmp::min(new_selected - half_visible, total - visible_count);
                        } else {
                            app.scroll_offset = 0;
                        }
                    }
                    
                    KeyCode::Home => {
                        app.selected = Some(0);
                        app.last_selected = Some(0);
                        app.scroll_offset = 0;
                    }
                    KeyCode::End => {
                        
                        let count = if !filtered_displayed.is_empty() {
                            filtered_displayed.len()
                        } else {
                            displayed.len()
                        };

                        if count > 0 {
                            let last_idx = count.saturating_add(2);
                            app.selected = Some(last_idx - 3);
                            app.last_selected = Some(last_idx);

                            let visible_count = cmp::max(
                                (terminal.size()?.height as usize).saturating_sub(3),
                                1,
                            );
                            if last_idx >= 40 {
                                app.scroll_offset =
                                    last_idx.saturating_sub(visible_count).saturating_add(1);
                            } else {
                                app.scroll_offset = last_idx.saturating_sub(visible_count);
                            }
                        }
                    }
					KeyCode::Backspace => {
						if app.visual_mode { app.visual_mode = false; continue; }
						if app.selected.is_none() {
							app.scroll_offset = 0;
						} else {
							app.selected = None;
						}
					}
                    _ => {}
                }
            }
        }
    }
    Ok(())
}


fn build_status_msg(
    displayed: &[&CourseAction],
    now: NaiveDateTime,
) -> (Text<'static>, Option<(f64, String)>) {
    let mut text = Text::default();
    let mut gauge_data = None;

    
    if let Some(course) = displayed.iter().find(|&&c| is_course_ongoing(c, now)) {
        if let Some((start, end)) = parse_course_datetime(*course) {
            let total = (end - start).num_seconds().max(1) as f64;
            let elapsed = (now - start).num_seconds().max(0) as f64;
            let progress = (elapsed / total).min(1.0);

            let diff = end - now;
            let label = format!(
                "Ongoing: {}, {}h {}m {}s left",
                course.name.as_deref().unwrap_or("N/A"),
                diff.num_hours(),
                diff.num_minutes() % 60,
                diff.num_seconds() % 60
            );

            text.extend(Text::from(Spans::from(Span::styled(
                label,
                Style::default().add_modifier(Modifier::BOLD),
            ))));
            gauge_data = Some((progress, format!("{:.1}%", progress * 100.0)));
        } else {
            text.extend(Text::from(format!("Ongoing: {}", course.name.as_deref().unwrap_or("N/A"))));
        }
    }
    
    else if let Some(course) = displayed.iter().find(|&&c| {
        if let Some((start, _)) = parse_course_datetime(c) {
            start > now
        } else {
            false
        }
    }) {
        if let Some((start, _)) = parse_course_datetime(*course) {
            let diff = start - now;
            let status_text = format!(
                "Next class: {} in {}h {}m {}s",
                course.name.as_deref().unwrap_or("N/A"),
                diff.num_hours(),
                diff.num_minutes() % 60,
                diff.num_seconds() % 60
            );

            
            let prev_end_time = displayed
                .iter()
                .filter_map(|&c| {
                    if let Some((_, end)) = parse_course_datetime(c) {
                        if end <= now {
                            Some(end)
                        } else {
                            None
                        }
                    } else {
                        None
                    }
                })
                .max();

            
            let progress = if let Some(prev_end) = prev_end_time {
                let total_free_time = (start - prev_end).num_seconds().max(1) as f64;
                let elapsed_free_time = (now - prev_end).num_seconds().max(0) as f64;
                (elapsed_free_time / total_free_time).min(1.0)
            } else {
                0.0
            };

            text.extend(Text::from(Spans::from(Span::styled(
                status_text,
                Style::default().add_modifier(Modifier::BOLD),
            ))));
            gauge_data = Some((progress, format!("Free time: {:.1}%", progress * 100.0)));
        } else {
            text.extend(Text::from("Status unavailable"));
        }
    }
    
    else {
        text.extend(Text::from("No upcoming classes."));
    }

    (text, gauge_data)
}



fn build_table_row<'a>(
    course: &'a CourseAction,
    visible_index: usize,
    visible_slice: &[&CourseAction],
    idx: usize,
    next_index: Option<usize>,
    app: &App,
    now: NaiveDateTime,
) -> Row<'a> {
    let date = course.date.as_deref().unwrap_or("N/A");
    let time = format!(
        "{} - {}",
        course.timeFrom.as_deref().unwrap_or("N/A"),
        course.timeTo.as_deref().unwrap_or("N/A")
    );
    let typ = &course.class_type;
    let course_display = &course.name;
    let place = course.place.as_deref().unwrap_or("N/A");
    let room = course.room.as_deref().unwrap_or("N/A");

    let day_display = if visible_index == 0 {
        course.day.as_deref().unwrap_or("")
    } else {
        let prev_day = visible_slice[visible_index - 1]
            .day
            .as_deref()
            .unwrap_or("");
        let curr_day = course.day.as_deref().unwrap_or("");
        if curr_day != prev_day {
            curr_day
        } else {
            ""
        }
    };

    let indicator = if let Some(selected) = app.selected {
        if selected == idx {
            if is_course_ongoing(course, now) {
                "> ONGOING"
            } else if Some(idx) == next_index {
                "> NEXT"
            } else {
                ">"
            }
        } else if is_course_ongoing(course, now) {
            "ONGOING"
        } else if Some(idx) == next_index {
            "NEXT"
        } else {
            ""
        }
    } else if is_course_ongoing(course, now) {
        "ONGOING"
    } else if Some(idx) == next_index {
        "NEXT"
    } else {
        ""
    };

    let style = if let Some(selected) = app.selected {
        if selected == idx {
            Style::default()
                .fg(Color::Black)
                .bg(Color::Blue)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default()
        }
    } else if let Some(auto_idx) = app.upcoming_index() {
        if idx == auto_idx {
            if is_course_ongoing(course, now) {
                Style::default()
                    .fg(Color::Black)
                    .bg(Color::Red)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default()
                    .fg(Color::Black)
                    .bg(Color::Green)
                    .add_modifier(Modifier::BOLD)
            }
        } else {
            Style::default()
        }
    } else {
        Style::default()
    };

    Row::new(vec![
        indicator.to_string(),
        day_display.to_string(),
        date.to_string(),
        time,
        typ.as_deref().unwrap_or("N/A").to_string(),
        course_display.as_deref().unwrap_or("N/A").to_string(),
        place.to_string(),
        room.to_string(),
    ])
    .style(style)
}


fn draw_ignore_overlay<B: Backend>(f: &mut ratatui::Frame<B>, area: Rect, app: &mut App) {
    let overlay_area = center_rect(60, 60, area);
    f.render_widget(Clear, overlay_area);
    let bg_block = Block::default().style(Style::default().bg(Color::Black));
    f.render_widget(bg_block, overlay_area);

    let ignore_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(0)].as_ref())
        .split(overlay_area);

    let header = "Ignore Menu (Enter to toggle)";
    let header_paragraph = Paragraph::new(header)
        .block(Block::default().borders(Borders::ALL).title("Ignore Classes"))
        .alignment(Alignment::Left);
    f.render_widget(header_paragraph, ignore_chunks[0]);

    let total = app.unique_courses.len();
    if app.ignore_overlay_index > total.saturating_sub(1) {
        app.ignore_overlay_index = total.saturating_sub(1);
    }

    let lines_available = ignore_chunks[1].height.saturating_sub(2) as usize;
    let half_lines = lines_available / 2;

    let scroll = if app.ignore_overlay_index >= half_lines && total > lines_available {
        cmp::min(
            app.ignore_overlay_index - half_lines,
            total - lines_available,
        )
    } else {
        0
    };

    let end = cmp::min(scroll + lines_available, total);
    let mut text_lines = Vec::new();

    for (i, course) in app
        .unique_courses
        .iter()
        .enumerate()
        .skip(scroll)
        .take(end - scroll)
    {
        let indicator = if app.ignored_ids.contains(&course.id.unwrap_or(0)) {
            "[X]"
        } else {
            "[ ]"
        };
        let prefix = if i == app.ignore_overlay_index { ">" } else { " " };
        let line = format!(
            "{} {} {}[{}]",
            prefix,
            indicator,
            course.name.as_deref().unwrap_or("N/A"),
            course.class_type.as_deref().unwrap_or("N/A")
        );
        text_lines.push(line);
    }

    let list_paragraph = Paragraph::new(text_lines.join("\n"))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .style(Style::default().bg(Color::Black).fg(Color::White)),
        )
        .alignment(Alignment::Left);
    f.render_widget(list_paragraph, ignore_chunks[1]);

    
    let clear_label = "[c]lear";
    let clear_area = Rect {
        x: overlay_area.x + overlay_area.width.saturating_sub(clear_label.len() as u16 + 2),
        y: overlay_area.y + overlay_area.height.saturating_sub(3),
        width: clear_label.len() as u16 + 2,
        height: 3,
    };
    let clear_paragraph = Paragraph::new(clear_label)
        .block(Block::default().borders(Borders::ALL))
        .alignment(Alignment::Center);
    f.render_widget(clear_paragraph, clear_area);
}


fn center_rect(percent_x: u16, percent_y: u16, area: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints(
            [
                Constraint::Percentage((100 - percent_y) / 2),
                Constraint::Percentage(percent_y),
                Constraint::Percentage((100 - percent_y) / 2),
            ]
            .as_ref(),
        )
        .split(area);
    let middle = popup_layout[1];
    let popup_layout = Layout::default()
        .direction(Direction::Horizontal)
        .constraints(
            [
                Constraint::Percentage((100 - percent_x) / 2),
                Constraint::Percentage(percent_x),
                Constraint::Percentage((100 - percent_x) / 2),
            ]
            .as_ref(),
        )
        .split(middle);
    popup_layout[1]
}

fn draw_week_grid<B: Backend>(f: &mut ratatui::Frame<B>, area: Rect, app: &mut App) {
    // Determine start of week (Monday) based on current date plus offset
    let today = Local::now().naive_local().date();
    let weekday = today.weekday();
    let monday_offset = match weekday {
        Weekday::Mon => 0,
        Weekday::Tue => -1,
        Weekday::Wed => -2,
        Weekday::Thu => -3,
        Weekday::Fri => -4,
        Weekday::Sat => -5,
        Weekday::Sun => -6,
    };
    let week_start = today + Duration::days((monday_offset as i64) + (app.week_offset as i64) * 7);

    // Collect days in the displayed week
    let mut days: Vec<NaiveDate> = Vec::with_capacity(7);
    for i in 0..7 { days.push(week_start + Duration::days(i)); }

    // Group courses by weekday and find global time range
    let mut per_day: Vec<Vec<&CourseAction>> = vec![Vec::new(); 7];
    let mut min_minutes: i32 = 24 * 60; // minutes since midnight
    let mut max_minutes: i32 = 0;
    for &course in &app.courses {
        if let Some(id) = course.id { if app.ignored_ids.contains(&id) { continue; } }
        if let Some((start_dt, end_dt)) = parse_course_datetime(course) {
            let d = start_dt.date();
            if d >= days[0] && d <= days[6] {
                let idx = (d - days[0]).num_days() as usize;
                per_day[idx].push(course);
                let start_m = start_dt.time().num_seconds_from_midnight() as i32 / 60;
                let end_m = end_dt.time().num_seconds_from_midnight() as i32 / 60;
                if start_m < min_minutes { min_minutes = start_m; }
                if end_m > max_minutes { max_minutes = end_m; }
            }
        }
    }
    // Compute lane (overlap) counts per day (greedy interval coloring)
    let mut per_day_lane_counts: Vec<usize> = vec![0; 7];
    for i in 0..7 {
        let mut intervals: Vec<(i32, i32)> = Vec::new();
        for &course in &per_day[i] {
            if let Some((start_dt, end_dt)) = parse_course_datetime(course) {
                let s = start_dt.time().num_seconds_from_midnight() as i32 / 60;
                let e = end_dt.time().num_seconds_from_midnight() as i32 / 60;
                intervals.push((s, e));
            }
        }
        intervals.sort_by_key(|(s, _)| *s);
        let mut lane_ends: Vec<i32> = Vec::new();
        for (s, e) in intervals {
            let mut placed = false;
            for end_ref in &mut lane_ends {
                if *end_ref <= s {
                    *end_ref = e;
                    placed = true;
                    break;
                }
            }
            if !placed { lane_ends.push(e); }
        }
        per_day_lane_counts[i] = lane_ends.len().max(1);
    }
    if min_minutes >= max_minutes {
        min_minutes = 8 * 60;
        max_minutes = 18 * 60;
    }
    // Clamp the visible range to reasonable bounds
    min_minutes = min_minutes.min(9 * 60).max(6 * 60);
    max_minutes = max_minutes.max(15 * 60).min(22 * 60);
    let total_minutes = (max_minutes - min_minutes).max(60) as u16;

    // Optional top header for hours
    let v_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(2), Constraint::Min(0)].as_ref())
        .split(area);
    let header_area = v_layout[0];
    let grid_area = v_layout[1];
    let label_width: u16 = 12;

    // Render centered header across the full width so it aligns with bottom Time widget
    let header_inner = header_area;
    if header_inner.width > 0 && header_inner.height > 0 {
        let iso_week = week_start.iso_week().week();
        let week_parity = if iso_week % 2 == 0 { "even" } else { "odd" };
        let header_text = format!("Week {} ({})\n←  h/l  →", iso_week, week_parity);
        let mut style = Style::default();
        if app.week_offset == 0 { style = style.fg(Color::Yellow).add_modifier(Modifier::BOLD); }
        let header_para = Paragraph::new(header_text)
            .alignment(Alignment::Center)
            .style(style);
        f.render_widget(header_para, header_inner);
    }

    // Determine visible day indices: Mon-Fri always; Sat/Sun only if they have classes
    let mut day_indices: Vec<usize> = (0..5).collect();
    if !per_day[5].is_empty() { day_indices.push(5); }
    if !per_day[6].is_empty() { day_indices.push(6); }

    // Split into N day rows with proportional height based on overlap lanes
    let n_days = day_indices.len().max(1) as u16;
    let mut day_constraints: Vec<Constraint> = Vec::with_capacity(n_days as usize);
    let total_weight: u32 = day_indices
        .iter()
        .map(|&idx| per_day_lane_counts[idx].max(1) as u32)
        .sum::<u32>()
        .max(1);
    let mut acc_percent: u16 = 0;
    for (j, &idx) in day_indices.iter().enumerate() {
        let weight = per_day_lane_counts[idx].max(1) as u32;
        if j == (n_days as usize - 1) {
            // assign the remainder to the last to ensure total 100%
            day_constraints.push(Constraint::Percentage(100u16.saturating_sub(acc_percent)));
        } else {
            let pct = ((weight * 100) / total_weight) as u16;
            let pct = pct.max(1); // ensure visible
            acc_percent = acc_percent.saturating_add(pct);
            day_constraints.push(Constraint::Percentage(pct));
        }
    }
    let day_rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints(&day_constraints[..])
        .split(grid_area);

    let now_time = Local::now().naive_local();
    let show_now_line = app.week_offset == 0; // show only for current week
    // Draw each day row with time track and class blocks
    for (row_idx, row) in day_rows.iter().enumerate() {
        let i = day_indices[row_idx];
        let day_date = days[i];
        let left_right = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Length(label_width), Constraint::Min(0)].as_ref())
            .split(*row);
        let label_area = left_right[0];
        let track_area = left_right[1];

        // Day label
        let title = format!("{} {:02}.{:02}.", weekday_label(day_date.weekday()), day_date.day(), day_date.month());
        let mut label_block = Block::default().borders(Borders::ALL).title("Day");
        if app.week_offset == 0 && day_date == today {
            label_block = label_block.border_style(Style::default().fg(Color::Yellow));
        }
        let label_para = Paragraph::new(title)
            .block(label_block)
            .alignment(Alignment::Center);
        f.render_widget(label_para, label_area);

        // Track background
        let mut track_block = Block::default().borders(Borders::ALL).title("Schedule");
        if app.week_offset == 0 && day_date == today { track_block = track_block.border_style(Style::default().fg(Color::Yellow)); }
        f.render_widget(track_block, track_area);

        let track_inner = Rect { x: track_area.x + 1, y: track_area.y + 1, width: track_area.width.saturating_sub(2), height: track_area.height.saturating_sub(2) };
        if track_inner.width == 0 || track_inner.height == 0 { continue; }

        // Compute lane assignments for this day (greedy)
        let mut lane_ends: Vec<i32> = Vec::new();
        let mut day_courses_sorted = per_day[i].clone();
        day_courses_sorted.sort_by_key(|c| parse_course_datetime(c).map(|(s, _)| s));

        // Lane metrics
        let lane_count = per_day_lane_counts[i].max(1) as u16;
        let lane_height = (track_inner.height / lane_count).max(1);

        // Draw course blocks
        for course in &day_courses_sorted {
            let (start_dt, end_dt) = match parse_course_datetime(course) { Some(v) => v, None => continue };
            let start_m = start_dt.time().num_seconds_from_midnight() as i32 / 60;
            let end_m = end_dt.time().num_seconds_from_midnight() as i32 / 60;
            // Map to x coordinates
            let start_offset = (start_m - min_minutes).max(0) as u16;
            let end_offset = (end_m - min_minutes).max(0) as u16;
            let x_start = track_inner.x.saturating_add((start_offset as u32 * track_inner.width as u32 / total_minutes as u32) as u16);
            let x_end = track_inner.x.saturating_add((end_offset as u32 * track_inner.width as u32 / total_minutes as u32) as u16);
            let mut width = x_end.saturating_sub(x_start).max(1);
            if x_start + width > track_inner.x + track_inner.width { width = (track_inner.x + track_inner.width).saturating_sub(x_start); }
            // Assign lane index
            let mut lane_idx: u16 = 0;
            let mut placed = false;
            for (li, end_ref) in lane_ends.iter_mut().enumerate() {
                if *end_ref <= start_m {
                    *end_ref = end_m;
                    lane_idx = li as u16;
                    placed = true;
                    break;
                }
            }
            if !placed { lane_ends.push(end_m); lane_idx = (lane_ends.len() as u16 - 1).min(lane_count.saturating_sub(1)); }

            let y_start = track_inner.y.saturating_add(lane_idx.saturating_mul(lane_height));
            let class_rect = Rect { x: x_start, y: y_start, width, height: lane_height.max(1) };
            let title = if let Some(abbr) = course.abbr.as_deref() { if !abbr.is_empty() { abbr.to_string() } else { course.name.as_deref().unwrap_or("N/A").to_string() } } else { course.name.as_deref().unwrap_or("N/A").to_string() };
            let label = format!("{} {}-{}", title, start_dt.format("%H:%M"), end_dt.format("%H:%M"));
            let ongoing = is_course_ongoing(course, now_time);
            let ctype_color = class_type_color_short(course.class_type.as_deref());
            let border_style = if ongoing { Style::default().fg(ctype_color).add_modifier(Modifier::BOLD) } else { Style::default().fg(ctype_color) };
            let mut block = Block::default()
                .borders(Borders::ALL)
                .title(label)
                .title_alignment(Alignment::Center)
                .border_style(border_style)
                .style(Style::default());
            f.render_widget(block, class_rect);

            // Inner content areas inside the bordered block
            let inner = Rect { x: class_rect.x + 1, y: class_rect.y + 1, width: class_rect.width.saturating_sub(2), height: class_rect.height.saturating_sub(2) };
            if inner.width == 0 || inner.height == 0 { continue; }
            let header_height: u16 = if inner.height >= 4 { 4 } else { inner.height };
            let body_height: u16 = inner.height.saturating_sub(header_height);
            let header_rect = Rect { x: inner.x, y: inner.y, width: inner.width, height: header_height };
            let body_rect = Rect { x: inner.x, y: inner.y + header_height, width: inner.width, height: body_height };

            // Header: centered room/place, then type/teacher (avoid duplicating abbr/time which is in block title)
            let mut header_lines: Vec<String> = Vec::new();
            let mut line1: Vec<String> = Vec::new();
            if let Some(place) = course.place.as_deref() { if !place.is_empty() { line1.push(place.to_string()); } }
            if let Some(room) = course.room.as_deref() { if !room.is_empty() { line1.push(format!("{}", room)); } }
            if !line1.is_empty() { header_lines.push(line1.join(" | ")); }
            let mut line2: Vec<String> = Vec::new();
            if let Some(t) = course.class_type.as_deref() { if !t.is_empty() { line2.push(t.to_string()); } }
            if !line2.is_empty() { header_lines.push(line2.join(" | ")); }
            let header_text = header_lines.join("\n");
            let header_para = Paragraph::new(header_text).alignment(Alignment::Center).wrap(Wrap { trim: true });
            f.render_widget(header_para, header_rect);

            // Body: remove extra left-aligned details per request
            if body_rect.height > 0 {
                // no-op
            }
        }
    }

    // Draw a single current-time vertical line across all day rows (not repeated per row)
    // Render this BEFORE overlays so it's under widgets like help/time/ignored indicators
    if show_now_line {
        let now_m = now_time.time().num_seconds_from_midnight() as i32 / 60;
        if now_m >= min_minutes && now_m <= max_minutes {
            let track_x = grid_area.x + label_width + 1; // align with track_inner.x
            let track_w = grid_area.width.saturating_sub(label_width + 2); // align with track_inner.width
            if track_w > 0 {
                let offset = (now_m - min_minutes) as u16;
                let x_now = track_x.saturating_add((offset as u32 * track_w as u32 / total_minutes as u32) as u16);
                let line_rect = Rect { x: x_now, y: grid_area.y, width: 1, height: grid_area.height };
                let mut line_str = String::new();
                for _ in 0..line_rect.height { line_str.push('│'); line_str.push('\n'); }
                if !line_str.is_empty() { line_str.pop(); }
                let line_para = Paragraph::new(line_str)
                    .style(Style::default().fg(Color::Red))
                    .alignment(Alignment::Left);
                f.render_widget(line_para, line_rect);
            }
        }
    }
}

fn weekday_label(wd: Weekday) -> &'static str {
    match wd {
        Weekday::Mon => "Mon",
        Weekday::Tue => "Tue",
        Weekday::Wed => "Wed",
        Weekday::Thu => "Thu",
        Weekday::Fri => "Fri",
        Weekday::Sat => "Sat",
        Weekday::Sun => "Sun",
    }
}

fn class_type_color_short(class_type: Option<&str>) -> Color {
    let t = class_type.unwrap_or("").to_lowercase();
    // Match startswith for common abbreviations used (Se, Cv, Pr)
    if t.starts_with("se") { return Color::Cyan; } // Seminar
    if t.starts_with("cv") { return Color::Green; } // Exercise
    if t.starts_with("pr") { return Color::Magenta; } // Lecture/Practice
    Color::White
}
fn draw_course_details<B: Backend>(
    f: &mut ratatui::Frame<B>,
    size: Rect,
    course: &CourseAction,
    selected: usize,
    next_index: Option<usize>,
    now: NaiveDateTime,
    app: &mut App,
) {
    let cache_dir = dirs::cache_dir().unwrap_or_else(|| PathBuf::from("."));
    let mut path = cache_dir.join("ujep_tui");
    fs::create_dir_all(&path).ok();

    path.push("course_details");
    fs::create_dir_all(&path).ok();

    path.push(format!(
        "{}_{}_{}.json",
        course.dept.as_deref().unwrap_or("N/A"),
        course.abbr.as_deref().unwrap_or("N/A"),
        course.year.as_deref().unwrap_or("N/A")
    ));

    let allowed_keys = vec![
        "anotace",
        "cvicici",
        "formaZkousky",
        "garanti",
        "jednotekCviceni",
        "jednotekPrednasek",
        "jednotekSeminare",
        "jednotkaCviceni",
        "jednotkaPrednasky",
        "jednotkaSeminare",
        "katedra",
        "kreditu",
        "maZapocetPredZk",
        "nazev",
        "podminujePredmety",
        "podminujiciPredmety",
        "pozadavky",
        "prednasejici",
        "prehledLatky",
        "typZkousky",
        "zkratka",
        "vyukaLS",
        "vyukaZS"
    ];

    let entries: Vec<String> = if let Ok(details) = fs::read_to_string(&path) {
        let details_json: serde_json::Value = serde_json::from_str(&details).unwrap_or_default();
        let mut items: Vec<String> = Vec::new();
        if let Some(obj) = details_json.as_object() {
            for (key, value) in obj {
                if allowed_keys.contains(&key.as_str()) {
                    let value = value.as_str().unwrap_or("N/A");
                    let value = value.replace("\r", "").replace("\t", "");
                    // one logical entry may span multiple lines, but scrolling should advance by entry
                    items.push(format!("{}:\n{}", key, value));
                }
            }
        }
        items
    } else {
        let fallback = format!(
            "ID: {}\nName: {}\nDepartment: {}\nAbbreviation: {}\nYear: {}\nSemester: {}\nDate: {}\nTime: {} - {}\nPlace: {}\nRoom: {}\nType: {}\nDay: {}\nWeek Type: {}\nWeek From: {}\nWeek To: {}\nNote: {}\nContact: {}\nStatus: {}\nTeaching Teacher Stag ID: {}",
            course.id.map_or("N/A".to_string(), |v| v.to_string()),
            course.name.as_deref().unwrap_or("N/A"),
            course.dept.as_deref().unwrap_or("N/A"),
            course.abbr.as_deref().unwrap_or("N/A"),
            course.year.as_deref().unwrap_or("N/A"),
            course.semester.as_deref().unwrap_or("N/A"),
            course.date.as_deref().unwrap_or("N/A"),
            course.timeFrom.as_deref().unwrap_or("N/A"),
            course.timeTo.as_deref().unwrap_or("N/A"),
            course.place.as_deref().unwrap_or("N/A"),
            course.room.as_deref().unwrap_or("N/A"),
            course.class_type.as_deref().unwrap_or("N/A"),
            course.day.as_deref().unwrap_or("N/A"),
            course.weekType.as_deref().unwrap_or("N/A"),
            course.weekFrom.map_or("N/A".to_string(), |v| v.to_string()),
            course.weekTo.map_or("N/A".to_string(), |v| v.to_string()),
            course.note.as_deref().unwrap_or("N/A"),
            course.contact.as_deref().unwrap_or("N/A"),
            course.statut.as_deref().unwrap_or("N/A"),
            course.teachingTeacherStagId.map_or("N/A".to_string(), |v| v.to_string()),
        );
        fallback.lines().map(|s| s.to_string()).collect()
    };

    f.render_widget(Clear, size);

    // Build per-entry display with scrolling by entry
    let total_entries = entries.len();
    if app.details_scroll_index > total_entries.saturating_sub(1) {
        app.details_scroll_index = total_entries.saturating_sub(1);
    }

    let lines_available = size.height.saturating_sub(4) as usize;
    let half_lines = lines_available / 2;

    // compute how many lines each entry occupies (pre-wrap, based on embedded newlines)
    let entry_line_counts: Vec<usize> = entries.iter().map(|e| e.lines().count()).collect();

    // choose a start entry so that selected entry is roughly centered
    let mut start_entry = 0usize;
    let mut acc = 0usize;
    for i in (0..=app.details_scroll_index).rev() {
        let c = entry_line_counts.get(i).copied().unwrap_or(1).max(1);
        if acc + c <= half_lines { start_entry = i; acc += c; } else { break; }
    }

    // accumulate entries until we fill available lines
    let mut used = 0usize;
    let mut displayed_spans: Vec<Spans> = Vec::new();
    let mut i = start_entry;
    while i < total_entries && used < lines_available {
        let entry = &entries[i];
        let is_selected_entry = i == app.details_scroll_index;
        for (j, line) in entry.lines().enumerate() {
            if used >= lines_available { break; }
            if j == 0 {
                let prefix = if is_selected_entry { ">" } else { " " };
                displayed_spans.push(Spans::from(vec![
                    Span::raw(prefix),
                    Span::raw(" "),
                    Span::raw(line.to_string()),
                ]));
            } else {
                let value_span = if is_selected_entry {
                    Span::styled(line.to_string(), Style::default().fg(Color::Yellow))
                } else {
                    Span::raw(line.to_string())
                };
                displayed_spans.push(Spans::from(vec![
                    Span::raw("    "), // extra indent for values
                    value_span,
                ]));
            }
            used += 1;
        }
        i += 1;
    }

    let details_block = Block::default().borders(Borders::ALL).title("Details");
    let details_text = Text::from(displayed_spans);
    let details_paragraph = Paragraph::new(details_text)
        .block(details_block)
        .alignment(Alignment::Left)
        .wrap(Wrap { trim: false });
    f.render_widget(details_paragraph, size);

    let label_text = if is_course_ongoing(course, now) {
        "ONGOING"
    } else if Some(selected) == next_index {
        "NEXT"
    } else {
        ""
    };
    if !label_text.is_empty() {
        let label_area = Rect {
            x: size.x + size.width.saturating_sub(10),
            y: size.y,
            width: 10,
            height: 3,
        };
        let label_block = Block::default().borders(Borders::ALL).title("Status");
        let label_paragraph = Paragraph::new(label_text)
            .block(label_block)
            .alignment(Alignment::Center);
        f.render_widget(Clear, label_area);
        f.render_widget(label_paragraph, label_area);
    }
}
