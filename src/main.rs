use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::env;
use rusqlite::{params, Connection, Result};
use chrono::{DateTime, Utc};
use colored::Colorize;

struct FileRecord {
    name: String,
    extension: String,
    location: String,
    last_modified: String,
    created: String,
    size: i64,
}

fn main() {
    let args: Vec<String> = env::args().collect();
    dbg!(&args);

    search_db("test1");

    //let result_rx = build_workers(4);
    //write_to_db(result_rx);

}

fn build_workers(thread_count: i16) -> mpsc::Receiver<FileRecord> {
    println!("Searching through the file tree");
    let range :i16 = thread_count;
    let (path_tx, path_rx) = mpsc::channel::<PathBuf>();
    let path_rx = Arc::new(Mutex::new(path_rx));

    let (record_tx, record_rx) = mpsc::channel::<FileRecord>();

    let mut worker_handles: Vec<thread::JoinHandle<()>> = Vec::new();

    for _i in 0..range {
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
                    Err(_e) => break,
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
}

fn sniff(dir: &Path, tx: &mpsc::Sender<PathBuf>) {

    let entries = match fs::read_dir(&dir) {
        Ok(entries) => entries,
        Err(e) => {
            println!("{} {}: {}", "Error reading directory".red(), dir.display(), e);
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

    let last_modified_converted: DateTime<Utc> = last_modified.into();
    let created_converted: DateTime<Utc> = created.into();

    let size = rx.metadata().unwrap().len() as i64;

    let file = FileRecord{
        name: String::from(name),
        extension: String::from(extension),
        location: String::from(location),
        last_modified: last_modified_converted.to_rfc3339(),
        created: created_converted.to_rfc3339(),
        size,
    };

    file
}
fn write_to_db (rx: mpsc::Receiver<FileRecord>) {
    let mut conn = Connection::open("fido_index.db").unwrap();
    match conn.execute(
        r#"CREATE TABLE IF NOT EXISTS fido_index (
        id INTEGER PRIMARY KEY,
        name TEXT NOT NULL,
        extension TEXT,
        location TEXT NOT NULL,
        created TEXT NOT NULL,
        last_modified TEXT NOT NULL,
        size INTEGER NOT NULL
        )"#,
        [],
    ) {
        Ok(_) => (),
        Err(e) => panic!("error creating database: {}", e),
    }

    let mut db_tx = conn.transaction().unwrap();
    let mut count: i32 = 0;

    while let Ok(record) = rx.recv() {
        match db_tx.execute(
            "INSERT INTO fido_index (name, extension, location, created, last_modified, size) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![record.name, record.extension, record.location, record.created, record.last_modified, record.size],
        ) {
            Ok(_) => count += 1,
            Err(e) => {
                eprintln!("{}: {}", "Error inserting into database".red() , e);
                continue;
            }
        }

        if count % 10000 == 0 {
            db_tx.commit().unwrap();
            db_tx = conn.transaction().unwrap();
        }
    }
    db_tx.commit().unwrap();
}
fn search_db (quarry: &str) -> rusqlite::Result<()> {

    let conn = Connection::open("fido_index.db")?;
    let mut stmt = conn.prepare("SELECT name, extension, location, created, last_modified, size FROM fido_index WHERE name LIKE ?1")?;

    let pattern = format!("%{}%", quarry);
    let rows = stmt.query_map(params![pattern], |row| {
        Ok(FileRecord {
            name: row.get(0)?,
            extension: row.get(1)?,
            location: row.get(2)?,
            created: row.get(3)?,
            last_modified: row.get(4)?,
            size: row.get(5)?,

        })
    })?;

    for result in rows {
        match result {
            Ok(record) => println!("Pretty print the struct here"),
            Err(e) => eprintln!("{:?}", e),
        }
    }

    Ok(())
}
