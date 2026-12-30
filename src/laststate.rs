use std::fs::{create_dir_all, read_to_string, rename};
use std::io::{Error, ErrorKind, Result};

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use toml::{from_str, to_string};

use crate::common::write;
use crate::{bookmark::Bookmark, common::last_state_path};

#[derive(Serialize, Deserialize, Default)]
pub struct FserLastState(pub HashMap<String, Bookmark>);

pub fn save_last_state(save: &FserLastState) -> Result<()> {
    let path = last_state_path()?;
    if let Some(parent) = path.parent() {
        create_dir_all(parent)?;
    }
    let contents = to_string(save).map_err(|err| Error::new(ErrorKind::InvalidData, err))?;
    write(&path, &contents)?;
    Ok(())
}

pub fn load_last_state() -> Result<FserLastState> {
    let path = last_state_path()?;
    let contents = match read_to_string(&path) {
        Ok(contents) => contents,
        Err(err) if err.kind() == ErrorKind::NotFound => return Ok(FserLastState::default()),
        Err(err) => return Err(err),
    };
    match from_str(&contents) {
        Ok(fsersave) => Ok(fsersave),
        Err(err) => {
            let _ = rename(&path, path.with_extension("corrupt"));
            Err(Error::new(ErrorKind::InvalidData, err))
        }
    }
}
