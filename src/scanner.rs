




use std::path::PathBuf;
use rayon::prelude::*;
use std::fs;





pub fn get_size(path: &PathBuf) -> std::io::Result<u128> {
    let size: u128 = fs::metadata(path)?.len() as u128;
    Ok(size)
}





pub fn search_for_name(search_path : &PathBuf, name : &String, recursive : bool) -> Vec<PathBuf>
{
    let Ok(eintraege) = fs::read_dir(search_path) else { return Vec::new()};

    eintraege
        .flatten()
        .par_bridge()
        .flat_map(|entry| match entry.file_type() {
            Ok(t) if t.is_dir() && recursive => search_for_name(&entry.path(), name, recursive),
            Ok(t) if t.is_file() && entry.file_name().to_string_lossy() == name.as_str() => vec![entry.path()],
            _ => Vec::new(),
        })
        .collect()
}