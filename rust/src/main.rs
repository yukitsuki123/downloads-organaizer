use std::fs::{self, DirEntry};
use std::io;
fn main() -> io::Result<()> {
    let mut files: Vec<&str> = vec![
        "pictures", "apps", "zip", "audio", "videos", "others", "docs",
    ];
    let entries: Vec<DirEntry> = fs::read_dir("bench")?.collect::<io::Result<_>>()?;
    for entry in &entries {
        if entry.file_type()?.is_dir() {
            files.retain(|file| entry.file_name() != *file);
        }
    }
    for file in &files {
        fs::create_dir(format!("bench/{file}"))?;
        println!("Dirs created: {:?}", files);
    }
    for entry in &entries {
        if !entry.file_type()?.is_dir() {
            if let Some(ext) = entry.path().extension() {
                println!("{:?}", ext);
            }
        }
    }
    Ok(())
}
