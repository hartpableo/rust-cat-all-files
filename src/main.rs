use std::fs;
use std::path::PathBuf;
use std::error::Error;

/// A program that reads all files in the current directory with file names as labels

fn main() -> Result<(), Box<dyn Error>> {
    let files = get_files()?;
    for file in files {
        println!("File: {}", file.display());
    }

    Ok(())
}

fn get_files() -> Result<Vec<PathBuf>, Box<dyn Error>> {
    let mut files = Vec::new();

    for entry in fs::read_dir(".")? {
        let entry = entry?;
        let path = entry.path();

        // Filter out subdirectories
        if path.is_file() {
            files.push(path);
        }
    }

    Ok(files)
}
