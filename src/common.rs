use std::{
    fs::{File, read_to_string, rename},
    io::{Error, ErrorKind, Result, Write},
    path::{Path, PathBuf},
};

use directories::ProjectDirs;

fn save_path() -> Result<ProjectDirs> {
    let dirs = ProjectDirs::from("sh.surge", "maero", "fser")
        .ok_or_else(|| Error::new(ErrorKind::NotFound, "could not determine data directory"))?;
    Ok(dirs)
}

pub fn bookmarks_path() -> Result<PathBuf> {
    Ok(save_path()?.data_dir().join("bookmarks.toml"))
}

pub fn config_path() -> Result<PathBuf> {
    Ok(save_path()?.config_local_dir().join("config.toml"))
}

pub fn write(path: &Path, contents: &str) -> Result<()> {
    if let Ok(existing) = read_to_string(path) {
        if existing == contents {
            return Ok(());
        }
    }
    let tmp_path = path.with_extension("tmp");
    let mut tmp = File::create(&tmp_path)?;
    tmp.write_all(contents.as_bytes())?;
    tmp.sync_all()?;
    rename(&tmp_path, &path)?;
    Ok(())
}
