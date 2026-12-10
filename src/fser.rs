use std::{
    fmt::{Display, Formatter},
    io::Result,
};

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::{
    DefaultTerminal, Frame,
    layout::{Constraint, Layout},
    style::Stylize,
    widgets::{ListState, Paragraph},
};
use rbook::{Epub, epub::reader::EpubReader};

use crate::{
    bindhelp::{self, render_bindhelp},
    bookmark::{self, Bookmark, FserSave, render_bookmarks, save_bookmarks},
    config::FserConfig,
    error::{self, render_error_page},
    fsermain::{render_footer, render_header},
    meta::{self, render_meta},
    reader::{self, FserReader},
};

pub struct Fser {
    pub ebook_path: String,
    pub config: FserConfig,
    pub bookmarks: FserSave,
    pub bookmarks_list: ListState,
    pub state: FserState,
    pub footer_notif: Option<String>, // currently inly used fir biikmarks..
    pub error: Option<String>,
}

#[derive(PartialEq, Eq)]
pub enum FserState {
    Bookmark,
    BindHelp,
    Reading,
    Meta,
    Error,
    Quit,
}

impl Display for FserState {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                FserState::Bookmark => "Bookmark menu",
                FserState::BindHelp => "Bind help",
                FserState::Reading => "Reading",
                FserState::Meta => "Viewing metadata",
                _ => "",
            }
        )
    }
}

impl Fser {
    pub fn new(path: String) -> Self {
        Self {
            ebook_path: path,
            config: FserConfig::default(),
            bookmarks: FserSave::default(),
            bookmarks_list: ListState::default().with_selected(Some(0)),
            state: FserState::Reading,
            footer_notif: None,
            error: None,
        }
    }

    pub fn send_error(&mut self, message: String) {
        self.error = Some(message);
        self.state = FserState::Error;
    }

    pub fn send_footer_notif(&mut self, message: String) {
        self.footer_notif = Some(message);
    }

    pub fn save_and_quit(&mut self, reader: &FserReader) {
        if self.config.bookmarks {
            let (page_index, scroll) = reader.highlight();
            self.bookmarks
                .last_state
                .entry(self.ebook_path.clone())
                .and_modify(|bm| {
                    bm.page_index = page_index;
                    bm.scroll = scroll as u16;
                })
                .or_insert(Bookmark {
                    page_index: page_index,
                    scroll: scroll as u16,
                    comment: None,
                });
            if let Err(err) = save_bookmarks(&self.bookmarks) {
                eprintln!("Failed to save bookmarks: {}", err);
            }
        }
        self.state = FserState::Quit;
    }
}
