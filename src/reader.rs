use std::{collections::hash_map::Entry, io::Cursor};

use crossterm::event::{KeyCode, KeyEvent};
use html2text::from_read;
use ratatui::{
    Frame,
    layout::Rect,
    style::{Modifier, Stylize},
    widgets::{List, Paragraph},
};

use crate::{
    bookmark::{Bookmark, save_bookmarks},
    fser::{Fser, FserState},
};

pub fn render_reader(fser: &mut Fser, frame: &mut Frame, area: Rect) {
    let Some(content) = &fser.current_content else {
        let error = Paragraph::new("Load failed").red().bold();
        frame.render_widget(error, area);
        return;
    };
    if fser.cached_lines.is_none() || fser.cached_width != area.width {
        let Ok(parsed) = from_read(Cursor::new(content.as_bytes()), area.width as usize) else {
            return;
        };
        let lines: Vec<String> = parsed.lines().map(|l| l.to_string()).collect();
        fser.cached_lines = Some(lines);
        fser.cached_width = area.width;
    }
    let list = List::new(fser.cached_lines.iter().flatten().map(String::as_str))
        .highlight_style(Modifier::REVERSED)
        .scroll_padding(if fser.config.center_scroll {
            (area.height / 2) as usize
        } else {
            0
        });
    frame.render_stateful_widget(list, area, &mut fser.scroll);
}

pub fn handle_keys(fser: &mut Fser, key: &KeyEvent) {
    match key.code {
        KeyCode::Char('n') => fser.next_chapter(),
        KeyCode::Char('p') => fser.prev_chapter(),
        KeyCode::Char('j') | KeyCode::Down => fser.scroll.select_next(),
        KeyCode::Char('d') => fser
            .scroll
            .select(Some(fser.scroll.selected().unwrap_or_default() + 5)),
        KeyCode::Char('k') | KeyCode::Up => fser.scroll.select_previous(),
        KeyCode::Char('u') => fser
            .scroll
            .select(Some(fser.scroll.selected().unwrap_or_default() - 5)),
        KeyCode::Char('g') => fser.scroll.select_first(),
        KeyCode::Char('G') => fser.scroll.select_last(),
        KeyCode::Char('b') => {
            if fser.config.bookmarks {
                add_or_remove_bookmark(fser)
            }
        }
        KeyCode::Char('B') => {
            if fser.config.bookmarks {
                fser.state = FserState::Bookmark
            }
        }
        KeyCode::Char('m') => fser.state = FserState::Meta,
        KeyCode::Char('?') | KeyCode::F(1) => fser.state = FserState::BindHelp,
        _ => {}
    };
}

fn add_or_remove_bookmark(fser: &mut Fser) {
    let new_bookmark = Bookmark {
        page_index: fser.page_index,
        scroll: fser.scroll.selected().unwrap_or_default() as u16,
    };
    let path = fser.ebook_path.clone();
    let bookmark_added: bool;
    match fser.bookmarks.bookmarks.entry(path) {
        Entry::Occupied(mut entry) => {
            let bookmarks = entry.get_mut();
            let before = bookmarks.len();
            bookmarks.retain(|bm| {
                !(bm.page_index == new_bookmark.page_index && bm.scroll == new_bookmark.scroll)
            });
            bookmark_added = if bookmarks.len() == before {
                bookmarks.push(new_bookmark);
                true
            } else {
                false
            }
        }
        Entry::Vacant(entry) => {
            entry.insert(vec![new_bookmark]);
            bookmark_added = true;
        }
    }
    if let Err(err) = save_bookmarks(&fser.bookmarks) {
        fser.send_error(format!("Cannot save bookmarks:\n{}", err));
    }
    fser.send_footer_notif(format!(
        "Bookmark {}",
        if bookmark_added { "added" } else { "deleted" },
    ));
}
