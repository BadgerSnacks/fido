# fido
Fido is a file indexer I am building in rust. It will use DFS to traverse a directory
logging all of the files and writing them to an SQLite database for easy searching. It will
make use of both multi threading and channels.