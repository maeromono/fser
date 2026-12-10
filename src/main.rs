mod bindhelp;
mod bookmark;
mod common;
mod config;
mod error;
mod fser;
mod fsercore;
mod fsermain;
mod meta;
mod reader;

use std::{
    env::args,
    path::{PathBuf, absolute},
    process::exit,
};

use ratatui::run;
use rbook::Epub;

use crate::{
    bookmark::{FserSave, load_bookmarks},
    config::{FserConfig, load_config},
    fser::Fser,
    reader::FserReader,
};

fn main() {
    let mut args = args().skip(1);
    let Some(da_sus_path) = args.next() else {
        eprintln!("!! No path was provided.\nUsage: fser (path to epub)");
        exit(1);
    };
    if args.next().is_some() {
        eprintln!("!! Provide ONLY a path to an EPUB file.");
        exit(1);
    }
    let da_path = absolute(PathBuf::from(da_sus_path)).expect("cannot convert path to absolute");
    if !da_path.exists() {
        eprintln!("!! Not a valid path.");
        exit(1);
    }
    let Ok(ebook) = Epub::options().skip_toc(true).open(&da_path) else {
        eprintln!("!! Not a valid EPUB file.");
        exit(1);
    };
    let path_string = da_path.to_string_lossy().into_owned();
    let mut fser = Fser::new(path_string.clone());
    let mut reader = FserReader::new(ebook);
    fser.config = load_config().unwrap_or_else(|err| {
        fser.send_error(format!(
            "Invalid configuration; defaults will be applied. Details:\n{}",
            err
        ));
        FserConfig::default()
    });
    if fser.config.bookmarks {
        fser.bookmarks = load_bookmarks().unwrap_or_else(|err| {
            fser.send_error(format!(
                "Failed to load bookmarks; falling back to defaults. Details:\n{}",
                err
            ));
            FserSave::default()
        });
    }
    let (page, line_offset): (usize, u16) = fser
        .bookmarks
        .last_state
        .get(&path_string)
        .map(|b| (b.page_index, b.scroll))
        .unwrap_or_else(|| (0, 0));
    reader.jump_to(page, line_offset.into());
    let content = reader.load_chapter().unwrap_or(String::from("Load failed"));
    reader.set_content(content);
    if let Err(err) = run(|term| fsercore::run(&mut fser, &mut reader, term)) {
        eprintln!("!! Terminal error: {}", err);
        exit(1);
    }
}
