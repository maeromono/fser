use std::{collections::hash_map::Entry, io::Cursor};

use crossterm::event::{KeyCode, KeyEvent};
use html2text::from_read;
use ratatui::{
    Frame,
    layout::Rect,
    style::{Modifier, Stylize},
    widgets::{List, ListState, Paragraph},
};
use rbook::{Epub, epub::metadata::EpubMetadata};

use crate::{
    bookmark::{Bookmark, save_bookmarks},
    fser::{Fser, FserState},
};

#[derive(Default)]
pub struct FserReader {
    ebook: Epub,
    ebook_title: String,
    current_content: Option<String>,
    page_index: usize,
    scroll: ListState,
    cached_lines: Option<Vec<String>>,
    cached_width: u16,
}

impl FserReader {
    pub fn new(ebook: Epub) -> Self {
        let ebook_title = if let Some(title) = ebook.metadata().title() {
            title.value().to_string()
        } else {
            "Title-less book".to_string()
        };
        Self {
            ebook,
            ebook_title,
            ..Default::default()
        }
    }

    pub fn title(&self) -> String {
        self.ebook_title.clone()
    }

    pub fn meta(&self) -> EpubMetadata {
        self.ebook.metadata()
    }

    pub fn spine_len(&self) -> usize {
        self.ebook.spine().len()
    }

    pub fn highlight(&self) -> (usize, usize) {
        (self.page_index, self.scroll.selected().unwrap_or_default())
    }

    pub fn jump_to(&mut self, page: usize, line_offset: usize) {
        self.page_index = page;
        self.scroll.select(Some(line_offset));
    }

    pub fn set_content(&mut self, content: String) {
        self.current_content = Some(content);
    }

    pub fn load_chapter(&mut self) -> Option<String> {
        let mut reader = self.ebook.reader();
        let content = reader.read(self.page_index).ok()?;
        Some(content.content().to_owned())
    }

    pub fn jump_to_chapter(&mut self, index: usize) {
        if index >= self.spine_len() {
            return;
        }
        self.page_index = index;
        self.scroll.select_first();
        self.refresh_content();
    }

    pub fn jump_to_top(&mut self) {
        self.scroll.select_first();
    }

    pub fn jump_to_bottom(&mut self) {
        self.scroll.select_last();
    }

    pub fn jump_to_line(&mut self, line_offset: usize) {
        self.scroll.select(Some(line_offset));
    }

    pub fn next_chapter(&mut self) {
        if self.page_index + 1 < self.spine_len() {
            self.page_index += 1;
            self.scroll.select_first();
            self.refresh_content();
        }
    }

    pub fn prev_chapter(&mut self) {
        if self.page_index > 0 {
            self.page_index -= 1;
            self.scroll.select_first();
            self.refresh_content();
        }
    }

    fn refresh_content(&mut self) {
        if let Some(content) = self.load_chapter() {
            self.current_content = Some(content);
        }
        self.cached_lines = None;
    }

    pub fn render(&mut self, fser: &mut Fser, frame: &mut Frame, area: Rect) {
        let Some(content) = &self.current_content else {
            let error = Paragraph::new("Load failed").red().bold();
            frame.render_widget(error, area);
            return;
        };
        if self.cached_lines.is_none() || self.cached_width != area.width {
            let Ok(parsed) = from_read(Cursor::new(content.as_bytes()), area.width as usize) else {
                return;
            };
            let lines: Vec<String> = parsed.lines().map(|l| l.to_string()).collect();
            self.cached_lines = Some(lines);
            self.cached_width = area.width;
        }
        let list = List::new(self.cached_lines.iter().flatten().map(String::as_str))
            .highlight_style(Modifier::REVERSED)
            .scroll_padding(if fser.config.center_scroll {
                (area.height / 2) as usize
            } else {
                0
            });
        frame.render_stateful_widget(list, area, &mut self.scroll);
    }

    pub fn handle_keys(&mut self, fser: &mut Fser, key: &KeyEvent) {
        match key.code {
            KeyCode::Char('n') => self.next_chapter(),
            KeyCode::Char('p') => self.prev_chapter(),
            KeyCode::Char('j') | KeyCode::Down => self.scroll.select_next(),
            KeyCode::Char('d') => self
                .scroll
                .select(Some(self.scroll.selected().unwrap_or_default() + 5)),
            KeyCode::Char('k') | KeyCode::Up => self.scroll.select_previous(),
            KeyCode::Char('u') => self
                .scroll
                .select(Some(self.scroll.selected().unwrap_or_default() - 5)),
            KeyCode::Char('g') => self.scroll.select_first(),
            KeyCode::Char('G') => self.scroll.select_last(),
            KeyCode::Char('b') => {
                if fser.config.bookmarks {
                    self.add_or_remove_bookmark(fser)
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

    fn add_or_remove_bookmark(&mut self, fser: &mut Fser) {
        let new_bookmark = Bookmark {
            page_index: self.page_index,
            scroll: self.scroll.selected().unwrap_or_default() as u16,
            comment: None,
        };
        let path = fser.ebook_path.clone();
        let bookmark_added: bool = match fser.bookmarks.bookmarks.entry(path) {
            Entry::Occupied(mut entry) => {
                let bookmarks = entry.get_mut();
                let before = bookmarks.len();
                bookmarks.retain(|bm| {
                    !(bm.page_index == new_bookmark.page_index && bm.scroll == new_bookmark.scroll)
                });
                if bookmarks.len() == before {
                    bookmarks.push(new_bookmark);
                    true
                } else {
                    false
                }
            }
            Entry::Vacant(entry) => {
                entry.insert(vec![new_bookmark]);
                true
            }
        };
        if let Err(err) = save_bookmarks(&fser.bookmarks) {
            fser.send_error(format!("Cannot save bookmarks:\n{}", err));
        }
        fser.send_footer_notif(format!(
            "Bookmark {}",
            if bookmark_added { "added" } else { "deleted" },
        ));
    }
}
