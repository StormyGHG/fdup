


use std::{path::{Path, PathBuf}, fs, io::{self, Result, Option}};



fn get_size(path : &PathBuf) -> Result<u128>
{
    let size : u128 = fs:metadata(&path)?.len() as u128;
    size
}