use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::{Instant, SystemTime};
use rusqlite::{Connection, Result};

struct FileRecord {
    name: String,
    extension: String,
    location: String,
    last_modified: std::time::SystemTime,
    created: std::time::SystemTime,
    size: u64,
}

fn main() {

    let result_rx = build_workers(4);
    write_to_db(result_rx);

}

fn build_workers(thread_count: i16) -> mpsc::Receiver<FileRecord> {
    let range :i16 = thread_count;
    let (path_tx, path_rx) = mpsc::channel::<PathBuf>();
    let path_rx = Arc::new(Mutex::new(path_rx));

    let (record_tx, record_rx) = mpsc::channel::<FileRecord>();

    let mut worker_handles: Vec<thread::JoinHandle<()>> = Vec::new();

    for i in 0..range {
        let path_rx_clone = Arc::clone(&path_rx);
        let record_tx_clone = record_tx.clone();

        let handle = thread::spawn(move || {
            loop {
                let path = {
                    let receiver = path_rx_clone.lock().unwrap();
                    receiver.recv()
                };
                match path {
                    Ok(p) => {
                        let record = file_processor(p);
                        record_tx_clone.send(record).unwrap();
                    },
                    Err(e) => break,
                }
            }
        });
        worker_handles.push(handle);
    }

    drop(record_tx);

    let dfs_handle = thread::spawn( move || {
        sniff(Path::new("./"), &path_tx);
        drop(path_tx);
    });

    dfs_handle.join().unwrap();
    for handle in worker_handles {
        handle.join().unwrap();
    }

    record_rx
    //for item in record_rx.iter() {
    //    println!("Name: {}", item.name);
    //}
}

fn write_to_db (tx: mpsc::Receiver<FileRecord>) {
    if std::path::Path::new("fido_index.db").exists() {
        return;
    } else {
        create_db();
    }

}

fn create_db() {
    let conn = match Connection::open("fido_index.db") {
        Ok(conn) => conn,
        Err(error) => {
            eprintln!("Failed to open database {error}");
            return;
        }
    };

}

fn sniff(dir: &Path, tx: &mpsc::Sender<PathBuf>) {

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

        if path.is_dir() {
            sniff(&path, &tx);
        } else {
            tx.send(path).unwrap();
        }
    }
}

fn file_processor (rx: PathBuf) -> FileRecord {

    let name = rx
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();

    let extension = rx
        .extension()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();

    let location = rx.display().to_string();

    let last_modified: std::time::SystemTime = rx.metadata().unwrap().modified().unwrap();
    let created: std::time::SystemTime = rx.metadata().unwrap().created().unwrap();

    let size = rx.metadata().unwrap().len();

    let file = FileRecord{
        name: String::from(name),
        extension: String::from(extension),
        location: String::from(location),
        last_modified,
        created,
        size,
    };

    file
}
