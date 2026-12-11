use std::{collections::hash_map::Entry, io::Cursor};

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyEventState, KeyModifiers};
use html2text::from_read;
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Modifier, Stylize},
    text::Line,
    widgets::{List, ListState, Paragraph},
};
use ratatui_textarea::{CursorMove, TextArea};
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
    chapter_index: usize,
    line_offset: ListState,
    cached_lines: Option<Vec<String>>,
    cached_width: u16,
    adding_bookmark: bool,
    bookmark_note_textarea: TextArea<'static>,
    cached_reader_lines: List<'static>,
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

    pub fn meta(&self) -> EpubMetadata<'_> {
        self.ebook.metadata()
    }

    pub fn spine_len(&self) -> usize {
        self.ebook.spine().len()
    }

    pub fn highlight(&self) -> (usize, usize) {
        (
            self.chapter_index,
            self.line_offset.selected().unwrap_or_default(),
        )
    }

    pub fn jump_to(&mut self, page: usize, line_offset: usize) {
        self.chapter_index = page;
        self.line_offset.select(Some(line_offset));
    }

    pub fn set_content(&mut self, content: String) {
        self.current_content = Some(content);
    }

    pub fn load_chapter(&mut self) -> Option<String> {
        let mut reader = self.ebook.reader();
        let content = reader.read(self.chapter_index).ok()?;
        Some(content.content().to_owned())
    }

    pub fn jump_to_chapter(&mut self, index: usize) {
        if index >= self.spine_len() {
            return;
        }
        self.chapter_index = index;
        self.line_offset.select_first();
        self.refresh_content();
    }

    pub fn jump_to_top(&mut self) {
        self.line_offset.select_first();
    }

    pub fn jump_to_line(&mut self, line_offset: usize) {
        self.line_offset.select(Some(line_offset));
    }

    pub fn next_chapter(&mut self) {
        if self.chapter_index + 1 < self.spine_len() {
            self.chapter_index += 1;
            self.line_offset.select_first();
            self.refresh_content();
        }
    }

    pub fn prev_chapter(&mut self) {
        if self.chapter_index > 0 {
            self.chapter_index -= 1;
            self.line_offset.select_first();
            self.refresh_content();
        }
    }

    fn refresh_content(&mut self) {
        if let Some(content) = self.load_chapter() {
            self.current_content = Some(content);
        }
        self.cached_lines = None;
    }

    pub fn render(&mut self, fser: &Fser, frame: &mut Frame, area: Rect) {
        let Some(content) = &self.current_content else {
            let error = Paragraph::new("No content...").red().bold();
            frame.render_widget(error, area);
            return;
        };
        let reader_layout = Layout::vertical([
            Constraint::Fill(1),
            Constraint::Length(if self.adding_bookmark { 1 } else { 0 }),
        ])
        .split(area);
        let reader_area = reader_layout[0].centered(
            Constraint::Max(76),
            Constraint::Max(fser.config.reader_height),
        );
        if self.cached_lines.is_none() || self.cached_width != area.width {
            let Ok(parsed) = from_read(Cursor::new(content.as_bytes()), 76) else {
                return;
            };
            let lines: Vec<String> = parsed.lines().map(|l| l.to_string()).collect();
            self.cached_lines = Some(lines);
            self.cached_width = area.width;
            self.reinit_cached_lines(fser.config.center_scroll, fser.config.reader_height);
        }
        frame.render_stateful_widget(
            &self.cached_reader_lines,
            reader_area,
            &mut self.line_offset,
        );
        if self.adding_bookmark {
            let bookmark_layout = Layout::horizontal([Constraint::Length(17), Constraint::Fill(1)])
                .split(reader_layout[1]);
            let note_par = Paragraph::new("Note (35 chars):").bold();
            frame.render_widget(note_par, bookmark_layout[0]);
            frame.render_widget(&self.bookmark_note_textarea, bookmark_layout[1]);
        }
    }

    pub fn handle_keys(&mut self, fser: &mut Fser, key: &KeyEvent) {
        if self.adding_bookmark {
            match key.code {
                KeyCode::Esc => self.adding_bookmark = false,
                KeyCode::Enter => {
                    if self.adding_bookmark {
                        self.add_or_remove_bookmark(fser);
                    }
                }
                _ => {
                    if self.bookmark_note_textarea.input(*key) {
                        let note_length = self.bookmark_note_textarea.lines()[0].len();
                        if note_length >= 35 {
                            self.bookmark_note_textarea.move_cursor(CursorMove::End);
                            let extra_chars = note_length - 35;
                            for _ in 0..extra_chars {
                                self.bookmark_note_textarea.input(KeyEvent {
                                    code: KeyCode::Backspace,
                                    modifiers: KeyModifiers::NONE,
                                    kind: KeyEventKind::Press,
                                    state: KeyEventState::empty(),
                                });
                            }
                        }
                    }
                }
            }
            return;
        }
        match key.code {
            KeyCode::Char('q') => fser.save_and_quit(self),
            KeyCode::Char('n') => self.next_chapter(),
            KeyCode::Char('p') => self.prev_chapter(),
            KeyCode::Char('j') | KeyCode::Down => self.line_offset.select_next(),
            KeyCode::Char('d') => self
                .line_offset
                .select(Some(self.line_offset.selected().unwrap_or_default() + 5)),
            KeyCode::Char('k') | KeyCode::Up => self.line_offset.select_previous(),
            KeyCode::Char('u') => self
                .line_offset
                .select(Some(self.line_offset.selected().unwrap_or_default() - 5)),
            KeyCode::Char('g') => self.line_offset.select_first(),
            KeyCode::Char('G') => self.line_offset.select_last(),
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
        let path = fser.ebook_path.clone();
        let page = self.chapter_index;
        let scroll = self.line_offset.selected().unwrap_or_default() as u16;
        if let Entry::Occupied(mut entry) = fser.bookmarks.bookmarks.entry(path) {
            let bookmarks = entry.get_mut();
            let before = bookmarks.len();
            bookmarks.retain(|bm| !(bm.page_index == page && bm.scroll == scroll));
            if bookmarks.len() != before {
                if let Err(err) = save_bookmarks(&fser.bookmarks) {
                    fser.send_error(format!("Cannot save bookmarks:\n{}", err));
                }
                fser.send_footer_notif("Bookmark deleted".to_string());
                return;
            }
        }
        if !self.adding_bookmark {
            self.adding_bookmark = true;
            return;
        }
        self.adding_bookmark = false;
        let note = self.bookmark_note_textarea.lines()[0].trim();
        let new_bookmark = Bookmark {
            page_index: page,
            scroll,
            note: if note.is_empty() {
                None
            } else {
                Some(note.to_string())
            },
        };
        let path = fser.ebook_path.clone();
        let bookmark_added: bool = match fser.bookmarks.bookmarks.entry(path) {
            Entry::Occupied(mut entry) => {
                let bookmarks = entry.get_mut();
                bookmarks.push(new_bookmark);
                true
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
            if bookmark_added { "added" } else { "deleted" }
        ));
        self.bookmark_note_textarea = TextArea::default();
    }

    fn reinit_cached_lines(&mut self, center_scroll: bool, height: u16) {
        let lines: Vec<Line<'static>> = self
            .cached_lines
            .iter()
            .flatten()
            .map(|s| Line::raw(s.clone()))
            .collect();
        self.cached_reader_lines = List::new(lines)
            .highlight_style(Modifier::REVERSED)
            .scroll_padding(if center_scroll {
                (height / 2) as usize
            } else {
                0
            });
    }
}
