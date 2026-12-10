use std::{
    fs::{read_to_string, rename},
    io::{Error, ErrorKind, Result},
};

use serde::Deserialize;
use toml::from_str;

use crate::common::config_path;

#[derive(Deserialize)]
pub struct FserConfig {
    pub bookmarks: bool,
    pub center_scroll: bool,
    pub reader_height: u16,
}

impl Default for FserConfig {
    fn default() -> Self {
        Self {
            bookmarks: true,
            center_scroll: true,
            reader_height: 100,
        }
    }
}

pub fn load_config() -> Result<FserConfig> {
    let path = config_path()?;
    let contents = match read_to_string(&path) {
        Ok(contents) => contents,
        Err(err) if err.kind() == ErrorKind::NotFound => return Ok(FserConfig::default()),
        Err(err) => return Err(err),
    };
    match from_str(&contents) {
        Ok(fserconfig) => Ok(fserconfig),
        Err(err) => {
            let _ = rename(&path, path.with_extension("corrupt"));
            Err(Error::new(ErrorKind::InvalidData, err))
        }
    }
}
