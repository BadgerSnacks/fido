# FI&DO (File Indexer & Data Organizer)
Fido is a file indexer I am building in rust. It uses DFS to traverse a directory
logging all the files and writing them to an SQLite database for easy searching. It will
make use of both multi threading, channels, and structs.

## Current Functionality
- Fido will use a DFS (Depth First Search) algorithm to traverse through subsequent folders and log every file found.
- Fido takes advantage of multiple threads (Currently 4) to process files while still running the DFS algorithm
- Files will have Name, Extension, Location, Creation data, Last modified date, and size a logged.

## Road map
- Implementation of SQLite
- Function to write processed files to SQL database
- SQL query features
- Command line arguments
- Support for specific thread counts
- Pretty printing
- GUI