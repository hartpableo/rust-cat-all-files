use std::fs;
use std::path::PathBuf;
use std::error::Error;

/// A program that reads all files in the current directory with file names as labels
/// @todo: add support for "recursive" flag that will also get files from inner directories up to 1 level deeper

fn main() -> Result<(), Box<dyn Error>> {
    let files = get_files()?;

    read_files(&files)?;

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

fn read_files(files: &Vec<PathBuf>) -> Result<(), Box<dyn Error>> {
    for file in files {
        let file_path = file.display().to_string();
        println!("======== {} ========", file_path);
        let content = fs::read_to_string(file_path)?;
        println!("{}\n", content);
    }

    Ok(())
}
