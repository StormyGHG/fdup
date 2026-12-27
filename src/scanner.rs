use std::path::PathBuf;
use rayon::prelude::*;
use std::fs;
use std::io;

pub fn get_size(path: &PathBuf) -> std::io::Result<u128> {
    let size: u128 = fs::metadata(path)?.len() as u128;
    Ok(size)
}


pub fn get_hash(path: &PathBuf) -> Result<String, io::Error> {
    let data = fs::read(path)?;
    let hash = blake3::hash(&data);
    Ok(hash.to_hex().to_string())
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


pub fn search_content(search_path : &PathBuf, recursive : bool, size : u128, hash : &String) -> Result<Vec<PathBuf>, io::Error>
{
    let Ok(eintraege) = fs::read_dir(search_path) else { return Ok(Vec::new())};

    let results: Vec<PathBuf> = eintraege
        .flatten()
        .par_bridge()
        .filter_map(|entry| -> Option<PathBuf> {
            let file_type = entry.file_type().ok()?;
            
            if file_type.is_dir() && recursive {
                // Recurse into subdirectory and collect results
                match search_content(&entry.path(), recursive, size, hash) {
                    Ok(sub) => {
                        for path in sub {
                            return Some(path);
                        }
                        return None;
                    }
                    Err(_) => return None,
                }
            } else if file_type.is_file() {
                if let Ok(file_size) = get_size(&entry.path()) {
                    if file_size == size {
                        if let Ok(file_hash) = get_hash(&entry.path()) {
                            if file_hash == *hash {
                                return Some(entry.path());
                            }
                        }
                    }
                }
            }
            None
        })
        .collect();
    
    Ok(results)
}