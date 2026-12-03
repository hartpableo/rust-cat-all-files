use std::fs;
use std::env;
use std::error::Error;
use std::path::{Path, PathBuf};

/// A program that reads all files in the current directory with file names as labels

fn main() -> Result<(), Box<dyn Error>> {
    let mut recursive = false;
    let mut args = env::args().skip(1);

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-r" | "--recursive" => recursive = true,
            _ => {}
        }
    }

    let mut files = Vec::new();
    get_files(recursive, &mut files, Path::new("."), None)?;

    read_files(&files)?;

    Ok(())
}

fn get_files(
    recursive: bool,
    files: &mut Vec<PathBuf>,
    dir: &Path,
    level: Option<u8>,
) -> Result<(), Box<dyn Error>> {
    let current_level = level.unwrap_or(1);
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();

        // Filter out subdirectories
        if path.is_file() {
            files.push(path);
        }

        // Process subdirectory if process is recursive
        // Only up to 1 level deep
        else if path.is_dir() && recursive && current_level < 2 {
            get_files(recursive, files, &path, Some(current_level + 1))?;
        }
    }

    Ok(())
}

fn read_files(files: &Vec<PathBuf>) -> Result<(), Box<dyn Error>> {
    for file in files {
        let file_path = file.display().to_string();
        println!("======== {} ========", file_path);
        let content = fs::read_to_string(file_path)?;
        println!("{}\n", content);
    }

    Ok(())
}
