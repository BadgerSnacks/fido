use std::fs;
use std::path::Path;
use std::sync::mpsc;
use std::thread;
use std::collections::VecDeque;

struct FileRecord {
    name: String,
    extension: String,
    location: String,
    last_modified: String,
    created: String,
    size: u64,
}

fn main() {
    visit_dir(Path::new("./"));
}

fn visit_dir(dir: &Path) {
    let entries = match fs::read_dir(&dir) {
        Ok(entries) => entries,
        Err(e) => {
            println!("Error reading directory {}: {}", dir.display(), e);
            return;
        }
    };

    for entry in entries {
        let entry = match entry {
            Ok(e) => e,
            Err(e) => {
                println!("Error reading entry: {}", e);
                continue;
            }
        };

        let path = entry.path();
        println!("Name: {}", path.display());

        if path.is_dir() {
            visit_dir(&path);
        }
    }
}
