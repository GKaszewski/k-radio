CREATE TABLE station_list_links (
    owner_id TEXT PRIMARY KEY NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    digest TEXT NOT NULL UNIQUE,
    sealed_secret BLOB NOT NULL
);
