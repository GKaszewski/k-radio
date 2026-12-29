CREATE TABLE users (
    id TEXT PRIMARY KEY NOT NULL,
    username TEXT NOT NULL UNIQUE,
    email TEXT NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE refresh_sessions (
    id TEXT PRIMARY KEY NOT NULL,
    user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    token TEXT NOT NULL UNIQUE,
    expires_at TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE TABLE library_connections (
    user_id TEXT PRIMARY KEY NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    address TEXT NOT NULL,
    username TEXT NOT NULL,
    password BLOB NOT NULL,
    counts_plays INTEGER NOT NULL,
    publishes_stations INTEGER NOT NULL,
    refreshed_at INTEGER
);

CREATE TABLE tracks (
    user_id TEXT NOT NULL REFERENCES library_connections(user_id) ON DELETE CASCADE,
    id TEXT NOT NULL,
    details TEXT NOT NULL,
    PRIMARY KEY (user_id, id)
) WITHOUT ROWID;

CREATE TABLE measured_gains (
    user_id TEXT NOT NULL REFERENCES library_connections(user_id) ON DELETE CASCADE,
    track_id TEXT NOT NULL,
    decibels REAL NOT NULL,
    PRIMARY KEY (user_id, track_id)
) WITHOUT ROWID;

CREATE TABLE stations (
    id TEXT PRIMARY KEY NOT NULL,
    owner_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    colour TEXT NOT NULL,
    rules TEXT NOT NULL,
    directory_entry TEXT,
    created_at INTEGER NOT NULL
);

CREATE INDEX stations_by_owner ON stations(owner_id, created_at);

CREATE TABLE listening_links (
    station_id TEXT NOT NULL REFERENCES stations(id) ON DELETE CASCADE,
    kind TEXT NOT NULL,
    digest TEXT NOT NULL UNIQUE,
    sealed_secret BLOB NOT NULL,
    PRIMARY KEY (station_id, kind)
);

CREATE TABLE airings (
    station_id TEXT NOT NULL REFERENCES stations(id) ON DELETE CASCADE,
    starts_at INTEGER NOT NULL,
    track TEXT NOT NULL
);

CREATE INDEX airings_by_time ON airings(station_id, starts_at);

CREATE TABLE unsent_plays (
    id TEXT PRIMARY KEY NOT NULL,
    user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    track_id TEXT NOT NULL,
    heard_at INTEGER NOT NULL,
    due_at INTEGER NOT NULL,
    attempts INTEGER NOT NULL DEFAULT 0
);
