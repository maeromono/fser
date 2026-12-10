use std::io::Result;

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::{
    DefaultTerminal, Frame,
    layout::{Constraint, Layout},
    style::Stylize,
    widgets::Paragraph,
};

use crate::{
    bindhelp::{self, render_bindhelp},
    bookmark::{self, render_bookmarks},
    error::{self, render_error_page},
    fser::{Fser, FserState},
    fsermain::{render_footer, render_header},
    meta::{self, render_meta},
    reader::FserReader,
};
pub fn run(fser: &mut Fser, reader: &mut FserReader, term: &mut DefaultTerminal) -> Result<()> {
    while fser.state != FserState::Quit {
        term.draw(|frame| render(fser, reader, frame))?;
        match event::read()? {
            Event::Key(key) if key.kind == KeyEventKind::Press => {
                handle_keys(fser, reader, &key);
            }
            Event::Resize(_, _) => {}
            _ => {}
        }
    }
    Ok(())
}

fn render(fser: &mut Fser, reader: &mut FserReader, frame: &mut Frame) {
    let area = frame.area();
    if area.width < 40 || area.height < 25 {
        // vv terminal too small text
        let ttst = Paragraph::new(format!(
            "Terminal too small\nRequired 40x25\nCurrent {}x{}",
            area.width, area.height
        ))
        .red()
        .centered();
        frame.render_widget(ttst, area);
    } else {
        let main_layout = Layout::vertical([
            Constraint::Length(1),
            Constraint::Fill(1),
            Constraint::Length(1),
        ])
        .split(area.centered_horizontally(Constraint::Max(100)));
        render_header(&reader, frame, main_layout[0]);
        match fser.state {
            FserState::Bookmark => render_bookmarks(fser, frame, main_layout[1]),
            FserState::BindHelp => render_bindhelp(fser, frame, main_layout[1]),
            FserState::Reading => reader.render(fser, frame, main_layout[1]),
            FserState::Meta => render_meta(&reader, frame, main_layout[1]),
            FserState::Error => render_error_page(fser, frame, main_layout[1]),
            _ => {}
        }
        render_footer(fser, &reader, frame, main_layout[2]);
    }
}

fn handle_keys(fser: &mut Fser, reader: &mut FserReader, key: &KeyEvent) {
    match key.code {
        KeyCode::Char('q') => fser.save_and_quit(&reader),
        _ => match fser.state {
            FserState::Bookmark => bookmark::handle_keys(fser, reader, key),
            FserState::BindHelp => bindhelp::handle_keys(fser, key),
            FserState::Reading => reader.handle_keys(fser, key),
            FserState::Meta => meta::handle_keys(fser, key),
            FserState::Error => error::handle_keys(fser, key),
            _ => {}
        },
    };
}
