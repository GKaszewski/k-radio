# K-Radio Plan 1: First Station Implementation Plan

> **For agentic workers:** The owner types this code. Work one task at a time: explain, review what was typed, run the checks. Do not write the codebase for them. If they hand a task over, use superpowers:executing-plans. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** One hard-coded 90s station from Navidrome that plays continuously at a normal stream URL.

**Architecture:** `domain` picks songs and defines ports. `application` runs the live broadcast. Three adapters talk to Subsonic, ffmpeg and HTTP, and `bootstrap` wires them into one binary. Everything here is kept by later plans except the hard-coded settings.

**Tech Stack:** Rust 2024, tokio, axum 0.8, reqwest 0.13, ffmpeg with libmp3lame.

**Spec:** `docs/superpowers/specs/2026-12-29-k-radio-design.md`

## Where this fits

The spec covers several separate parts, so each gets its own plan, written when the one before it works:

1. **First station (this plan)**
2. Stations, rules, spacing, stored timeline, loudness measuring, SQLite
3. Accounts, library connection, listening links
4. Counting plays
5. Web page
6. Showing stations in Navidrome
7. Charts

Not in this plan, on purpose: accounts, storage, play counting and secret links. **Do not expose this version to the internet.**

## Global Constraints

- PCM between decoder and encoder: signed 16-bit little-endian, 44,100 Hz, stereo, so 176,400 bytes per second.
- Output: MP3, 192 kbps constant, 44.1 kHz stereo.
- Gain: the song's track gain, otherwise -8 dB.
- A broadcast stops 30 seconds after the last listener leaves. No listeners means no ffmpeg process.
- After three failed songs in a row: silence, and retries with growing pauses.
- Never write to the music library. Only current and next songs are held in a temporary folder, emptied at startup.
- `domain` knows nothing of Subsonic, ffmpeg, HTTP or tokio.
- K-Podcast `CODE_STYLE.md` applies: tests in a sibling `tests/` directory, ports named `...Port`, no panics or `.unwrap()` outside tests.
- Never log passwords or Subsonic query strings.
- Commits carry no co-author line.

## Review Focus

1. A song was deleted from Navidrome: Subsonic answers HTTP 200 with a JSON error, which must not be saved as audio (Task 2).
2. A file decodes to nothing: it counts as a failed song and must not spin in a fast loop (Task 4).
3. Someone joins just as the last listener's 30 seconds run out: they get audio, not a dead stream (Task 4).
4. A paused player stops reading: it is disconnected and others are unaffected (Task 5).
5. Titles with apostrophes, Polish letters or great length: the audio must not be corrupted (Task 5).

## Files

```
Cargo.toml  .gitignore  CODE_STYLE.md  Dockerfile
crates/domain/src/        errors.rs track.rs pool.rs airing.rs timeline.rs ports.rs testing.rs
crates/application/src/   broadcaster.rs live.rs pacer.rs
crates/adapters/subsonic/src/   client.rs response.rs
crates/adapters/ffmpeg/src/     engine.rs decoder.rs encoder.rs
crates/adapters/http-axum/src/  router.rs listen.rs icy.rs
crates/bootstrap/src/     main.rs settings.rs
```

Each crate also has `Cargo.toml`, `src/lib.rs` (not bootstrap) and `tests/`.

---

### Task 1: Workspace and domain

**Files:** the workspace files and everything under `crates/domain/`.
Tests: `crates/domain/tests/pool_test.rs`, `timeline_test.rs`

**Interfaces, produces:**

```rust
pub enum DomainError { NotFound(String), InvalidInput(String), Conflict(String),
    Unauthorized(String), Forbidden(String), Unavailable(String) }

pub struct TrackId(String);              // new(impl Into<String>), value() -> &str
pub struct Gain(f64);                    // Copy; new(f64), value(); Gain::FALLBACK = -8.0
pub struct Track { pub id: TrackId, pub title: String, pub artist: String,
    pub year: Option<u16>, pub duration: Duration, pub gain: Option<Gain> }
pub struct Pool(Vec<Track>);             // new(Vec<Track>) -> Result<Pool, DomainError>; tracks()
pub struct Airing { pub track: Track, pub starts_at: DateTime<Utc> }
                                         // position_at(now) -> Duration; covers(now) -> bool

pub struct Timeline { /* current, next, recent */ }   // Default
impl Timeline {
    pub fn tune_in(&mut self, now: DateTime<Utc>, pool: &Pool, random: &dyn RandomPort) -> Airing;
    pub fn upcoming(&mut self, pool: &Pool, random: &dyn RandomPort) -> Track;
    pub fn advance(&mut self, now: DateTime<Utc>, pool: &Pool, random: &dyn RandomPort) -> Airing;
}

// ports.rs. All traits are Send + Sync, async ones use async_trait.
trait RandomPort        { fn below(&self, upper: usize) -> usize; }
trait MusicCataloguePort{ async fn all_tracks(&self) -> Result<Vec<Track>, DomainError>; }
trait SongAudioPort     { async fn fetch(&self, id: &TrackId, destination: &Path) -> Result<(), DomainError>; }
trait AudioEnginePort   {
    fn decode(&self, file: &Path, start_at: Duration, gain: Gain) -> Result<Box<dyn PcmSourcePort>, DomainError>;
    fn encode(&self) -> Result<(Box<dyn PcmSinkPort>, Box<dyn EncodedSourcePort>), DomainError>;
}
trait PcmSourcePort     { async fn next_chunk(&mut self) -> Result<Option<Vec<u8>>, DomainError>; }
trait PcmSinkPort       { async fn write(&mut self, pcm: &[u8]) -> Result<(), DomainError>; }
trait EncodedSourcePort { async fn next_chunk(&mut self) -> Result<Option<Vec<u8>>, DomainError>; }
```

`Unavailable` is new compared with K-Mood: it means something outside K-Radio failed. `Duration` is `std::time::Duration`.

- [ ] **Step 1:** Run `git init` in `/Users/gabrielkaszewski/dev/k-radio`. Copy `.gitignore` from K-Mood and `CODE_STYLE.md` from K-Podcast, changing the name in it. Create the workspace `Cargo.toml` with K-Mood's `[workspace.package]`, release profile and the dependency versions you need. List only `crates/domain` as a member for now.
- [ ] **Step 2:** Create the domain types above. Derive `Debug, Clone, PartialEq` on the data types. `position_at` is zero before the start. `covers` is true from the start until just before the end. In `testing.rs`, behind a `test-helpers` feature, add `FixedRandom(usize)`, returning `self.0 % upper`, and `track(id: &str, seconds: u64) -> Track`.
- [ ] **Step 3:** Write the failing tests.

```rust
// pool_test.rs
fn an_empty_pool_is_refused()        // Pool::new(vec![]) is Err(InvalidInput)

// timeline_test.rs, with noon() = 2026-12-29T12:00:00Z
fn tuning_in_twice_gives_the_same_airing()
    // tune_in(noon), then tune_in(noon + 5 s): equal
fn first_tune_in_lands_inside_a_song()
    // track of 200 s, FixedRandom(90): position_at(noon) == 90 s, covers(noon)
fn after_a_long_silence_now_is_inside_a_song()
    // tune_in(noon), then tune_in(noon + 7 days): covers(noon + 7 days)
fn upcoming_is_what_advance_plays()
    // upcoming() called twice gives the same id; advance(later).track.id equals it,
    // and its starts_at == later
fn recent_songs_are_not_repeated()
    // pool of 10, 50 advances with FixedRandom(0): any 5 consecutive ids are all different
fn a_single_song_pool_keeps_playing()
    // pool of 1, 3 advances: no panic, same id
```

- [ ] **Step 4:** Run `cargo test -p domain --features test-helpers`. Expected: compile errors or failures for the missing methods.
- [ ] **Step 5:** Implement `Pool` and `Timeline`.
  - `recent` keeps the last `pool.len() / 2` ids, including the current one. A pick is `random.below(n)` among tracks not in `recent`, or among all tracks if none are left.
  - `tune_in` returns the current airing if it covers `now`. Otherwise it takes the planned next song or picks one, and starts it `random.below(3/4 of its seconds, at least 1)` seconds before `now`, so you never join in the last few seconds.
- [ ] **Step 6:** Run the tests again. Expected: 7 passed.
- [ ] **Step 7:** `git add -A && git commit -m "feat: add domain with tracks, pool and timeline"`

---

### Task 2: Subsonic adapter

**Files:** everything under `crates/adapters/subsonic/`. Borrow `auth_token` and the salt from `k-mood/crates/adapters/music/src/subsonic/client.rs`.
Tests: `tests/response_test.rs`, `tests/client_test.rs`

**Interfaces**
- Consumes: `Track`, `TrackId`, `Gain`, `DomainError`, `MusicCataloguePort`, `SongAudioPort`
- Produces: `SubsonicClient::new(base_url: String, username: String, password: String) -> Result<Self, DomainError>`, implementing both ports; `parse_songs(body: &str) -> Result<Vec<Track>, DomainError>`

- [ ] **Step 1:** Write the failing tests. For the client tests, start a small axum server on port 0 inside the test.

```rust
// response_test.rs
fn reads_songs()
    // {"subsonic-response":{"status":"ok","searchResult3":{"song":[
    //   {"id":"a1","title":"Kiss Me","artist":"Sixpence None the Richer","year":1997,
    //    "duration":208,"replayGain":{"trackGain":-8.66}}]}}}
    // -> one Track: year Some(1997), 208 s, gain Some(-8.66)
fn missing_year_and_gain_are_none()       // "replayGain":{} and no "year"
fn no_songs_is_an_empty_list()            // "searchResult3":{}
fn a_failed_answer_is_an_error()          // "status":"failed" -> Err(Unavailable), message included

// client_test.rs
async fn reads_every_page()
    // server gives 500 songs at songOffset=0 and 3 at 500 -> 503 tracks, 2 requests
async fn saves_song_audio()               // audio/flac body -> file has the same bytes
async fn a_json_error_is_not_saved_as_audio()
    // HTTP 200, application/json, status failed -> Err, and no file is left behind
async fn errors_do_not_contain_the_login()
    // unreachable server -> error text contains neither the username, "t=" nor "s="
```

- [ ] **Step 2:** Run `cargo test -p subsonic`. Expected: FAIL.
- [ ] **Step 3:** Implement it.
  - Every request sends `u`, `t`, `s`, `v=1.16.1`, `c=k-radio`, `f=json`.
  - `all_tracks` pages through `/rest/search3` with an empty `query`, `songCount=500`, `artistCount=0`, `albumCount=0`, and stops at a page with fewer than 500 songs.
  - `fetch` calls `/rest/stream` with `id` and `format=raw`. This gives the original file. Refuse JSON or XML content types, and write the body to disk in pieces, not all in memory (reqwest's `stream` feature, or `Response::chunk()`).
  - Use a 10-second connect timeout. Map reqwest errors with `without_url()`, because the URL contains the login token.
- [ ] **Step 4:** Run the tests again. Expected: 8 passed.
- [ ] **Step 5:** `git add -A && git commit -m "feat: add subsonic catalogue and audio"`

---

### Task 3: ffmpeg engine

**Files:** everything under `crates/adapters/ffmpeg/`. Test: `tests/engine_test.rs`

**Interfaces**
- Consumes: `AudioEnginePort` and its three stream ports, `Gain`
- Produces: `FfmpegEngine` (unit struct) implementing `AudioEnginePort`; `pub const PCM_CHUNK_BYTES: usize = 17_640;` (0.1 s)

- [ ] **Step 1:** Write the failing tests. Generate the inputs in the test with ffmpeg's `sine` source, into a `tempfile::tempdir()`.

```rust
async fn decodes_to_the_agreed_format()
    // 2 s flac, start 0 -> 352,800 bytes in total, every chunk length divisible by 4
async fn starts_in_the_middle()           // 6 s flac, start 2 s -> 705,600 bytes
async fn a_broken_file_is_an_error()      // a text file named x.flac -> next_chunk gives Err
async fn encodes_mp3()
    // write 2 s of zeros, drop the sink, read until None
    // -> more than 40,000 bytes, and ffprobe reports mp3, 44100, 2 channels
```

- [ ] **Step 2:** Run `cargo test -p ffmpeg`. Expected: FAIL.
- [ ] **Step 3:** Implement it with `tokio::process::Command`, `kill_on_drop(true)` and these exact arguments, which were tested for this plan:

```text
decode: -hide_banner -loglevel error -nostdin -ss <seconds> -i <file> -map 0:a:0 -vn
        -af volume=<gain>dB -ar 44100 -ac 2 -f s16le pipe:1
encode: -hide_banner -loglevel error -f s16le -ar 44100 -ac 2 -i pipe:0
        -c:a libmp3lame -b:a 192k -write_xing 0 -id3v2_version 0 -flush_packets 1 -f mp3 pipe:1
```

A read from a pipe can return less than you asked for. Fill each chunk, or stereo samples can be split between songs:

```rust
let mut chunk = Vec::with_capacity(PCM_CHUNK_BYTES);
while chunk.len() < PCM_CHUNK_BYTES {
    let missing = (PCM_CHUNK_BYTES - chunk.len()) as u64;
    if (&mut self.stdout).take(missing).read_buf(&mut chunk).await.map_err(unavailable)? == 0 {
        break;
    }
}
```

An empty chunk means the output ended: wait for the process, then return `Ok(None)` on success or `Err(Unavailable)` otherwise. The encoded source returns whatever arrives, up to 4,096 bytes, and owns the encoder process.

- [ ] **Step 4:** Run the tests again. Expected: 4 passed.
- [ ] **Step 5:** `git add -A && git commit -m "feat: add ffmpeg audio engine"`

---

### Task 4: Broadcaster

This is the heart of K-Radio. Take your time here.

**Files:** everything under `crates/application/`.
Tests: `tests/pacer_test.rs`, `tests/broadcaster_test.rs`

**Interfaces**
- Consumes: all ports and `Timeline` from Task 1
- Produces:

```rust
pub struct BroadcasterDeps { pub audio: Arc<dyn SongAudioPort>, pub engine: Arc<dyn AudioEnginePort>,
    pub random: Arc<dyn RandomPort>, pub pool: Pool, pub song_folder: PathBuf }
impl Broadcaster {
    pub fn new(deps: BroadcasterDeps) -> Arc<Self>;
    pub async fn join(self: &Arc<Self>) -> Listener;
    pub async fn is_live(&self) -> bool;
}
impl Listener {
    pub async fn next(&mut self) -> Option<Bytes>;   // None: the stream is over for this listener
    pub fn on_air(&self) -> Option<Airing>;
}
```

- [ ] **Step 1:** Write the failing tests with `#[tokio::test(start_paused = true)]`, so 30 seconds pass instantly. The fake engine's `encode` hands bytes straight through a channel. Its `decode` gives chunks filled with a number unique to each song. The fake audio port can be told to fail for chosen ids.

```rust
// pacer_test.rs
async fn runs_three_seconds_ahead_and_no_more()
    // wait() for 10 s of audio in 0.1 s chunks takes about 7 s of clock time

// broadcaster_test.rs
async fn nothing_runs_without_listeners()         // is_live() false, engine never called
async fn songs_follow_each_other()                // both songs' bytes arrive, nothing between them
async fn two_listeners_share_one_encoder()        // encode() called once
async fn a_late_listener_starts_with_recent_audio() // its first next() returns immediately
async fn stops_thirty_seconds_after_the_last_listener() // live at 29 s, not at 31 s
async fn joining_again_within_thirty_seconds_continues() // encode() still called once
async fn joining_as_it_stops_still_gives_audio()  // leave, 30 s pass, join -> next() is Some
async fn a_broken_song_is_skipped()               // first fetch fails -> the second song's bytes arrive
async fn an_empty_song_counts_as_failed()         // decode gives None at once, for every song
    // -> silence arrives, and fewer than 20 fetches happen in 60 s
async fn three_failures_give_silence_then_recovery()
    // all fail -> zero bytes arrive; then allow fetches -> song bytes arrive
async fn song_files_are_removed()                 // after stopping, song_folder is empty
```

- [ ] **Step 2:** Run `cargo test -p application`. Expected: FAIL.
- [ ] **Step 3:** Implement the pacer. Each wait is measured from the start, so small delays never add up:

```rust
const PCM_BYTES_PER_SECOND: u64 = 176_400;
const LEAD: Duration = Duration::from_secs(3);

pub async fn wait(&mut self, bytes: usize) {
    let due = Duration::from_micros(self.sent * 1_000_000 / PCM_BYTES_PER_SECOND);
    tokio::time::sleep_until(self.started + due.saturating_sub(LEAD)).await;
    self.sent += bytes as u64;
}
```

- [ ] **Step 4:** Implement `Live` in `live.rs`. It holds a `broadcast::Sender<Bytes>` with capacity 128, a backlog of the latest 96,000 bytes (4 seconds) and a `watch::Sender<Option<Airing>>`. `publish` and `listen` both hold the backlog lock while they use the sender, so a new listener neither misses nor repeats a chunk. A listener drains its backlog, then receives. `Lagged` and `Closed` both give `None`, which disconnects a stalled player.
- [ ] **Step 5:** Implement joining and stopping. Both take the same async lock, which is what makes a last-moment join safe:

```rust
async fn abandoned(&self, live: &Live, empty_since: &mut Option<Instant>) -> bool {
    if live.audio.receiver_count() > 0 {
        *empty_since = None;
        return false;
    }
    if empty_since.get_or_insert_with(Instant::now).elapsed() < GRACE {
        return false;
    }
    let mut current = self.live.lock().await;
    if live.audio.receiver_count() > 0 {
        return false;
    }
    *current = None;
    true
}
```

`join` locks `self.live`, listens to an existing broadcast or creates one, and spawns its loop. When the loop ends for any reason, it clears `self.live` only if it still holds this same broadcast (`Arc::ptr_eq`).

- [ ] **Step 6:** Implement the loop.
  1. Start the encoder, and a task that publishes everything it produces.
  2. `tune_in`, prepare that song from its current position, and publish it as on air.
  3. While it plays, prepare `upcoming()` in a spawned task. Preparing means: fetch to a `tempfile::TempPath` in `song_folder`, then decode from zero with the song's gain or `Gain::FALLBACK`.
  4. For each chunk: `pacer.wait`, write to the sink, then check `abandoned`.
  5. When the audio ends, call `advance(Utc::now())` and continue with the prepared song. Keep the `TempPath` alive while its song plays; dropping it deletes the file.
  6. A song fails if it cannot be prepared, returns an error, or gives no audio at all. Log its id and skip it. After three in a row, write zeros through the same pacer for 5 seconds before the next try, then 10, 20, 40 and at most 60. Any audio resets this.
  7. If the encoder fails, end the loop. Players reconnect and get a new broadcast.
- [ ] **Step 7:** Run the tests again. Expected: 12 passed.
- [ ] **Step 8:** `git add -A && git commit -m "feat: add broadcaster"`

---

### Task 5: Listening over HTTP

**Files:** everything under `crates/adapters/http-axum/`.
Tests: `tests/icy_test.rs`, `tests/listen_test.rs`

**Interfaces**
- Consumes: `Broadcaster::join`, `Listener::next`, `Listener::on_air`
- Produces: `router(broadcaster: Arc<Broadcaster>, station_name: String) -> axum::Router`; `IcyWeaver::new(every: usize)`, `weave(&mut self, audio: Bytes, title: &str) -> Bytes`

- [ ] **Step 1:** Write the failing tests.

```rust
// icy_test.rs
fn puts_a_title_after_every_interval()
    // every 4, audio "abcdefgh", title "A - B"
    // -> "abcd", 2, "StreamTitle='A - B';" padded with zeros to 32 bytes, "efgh", 0
fn the_split_of_the_audio_does_not_matter()   // one call or byte by byte: same output
fn an_unchanged_title_is_sent_once()          // later blocks are a single 0
fn awkward_titles_keep_the_audio_intact()
    // "Don't Speak", "Zażółć gęślą jaźń", "x';y", 10,000 letters:
    // removing the blocks gives back exactly the original audio

// listen_test.rs, with Task 4's fakes
async fn plain_players_get_plain_mp3()        // audio/mpeg, no icy-metaint header
async fn players_that_ask_get_titles()        // Icy-MetaData: 1 -> icy-metaint 16000, icy-name
async fn a_stalled_player_does_not_stop_others()
    // one client never reads, another receives 60 s of audio
async fn unknown_stations_are_not_found()     // /listen/other.mp3 -> 404
```

- [ ] **Step 2:** Run `cargo test -p http-axum`. Expected: FAIL.
- [ ] **Step 3:** Implement `weave`. A title block is one length byte, counting groups of 16, then the padded text:

```rust
pub fn weave(&mut self, mut audio: Bytes, title: &str) -> Bytes {
    let mut out = BytesMut::new();
    while audio.len() >= self.left {
        out.put(audio.split_to(self.left));
        self.put_title(&mut out, title);
        self.left = self.every;
    }
    self.left -= audio.len();
    out.put(audio);
    out.freeze()
}
```

`put_title` writes a single 0 if the title was already sent. Otherwise it cuts the title to at most 4,000 bytes at a character boundary, replaces `';` with `' ;`, and writes the block. 4,000 keeps the length within one byte.

- [ ] **Step 4:** Implement `GET /listen/dev.mp3`. Send `content-type: audio/mpeg`, `cache-control: no-store` and `icy-name`. Build the body with `futures_util::stream::unfold` over the listener. The title is `Artist - Title` of `on_air()`.
- [ ] **Step 5:** Run the tests again. Expected: 8 passed.
- [ ] **Step 6:** `git add -A && git commit -m "feat: serve the station over http"`

---

### Task 6: Run it for real

**Files:** `crates/bootstrap/src/main.rs`, `settings.rs`, `tests/settings_test.rs`, `Dockerfile`, `docs/findings-first-station.md`

**Interfaces**
- Consumes: everything above
- Produces: the `k-radio` binary, and `Settings::from_vars(get: impl Fn(&str) -> Option<String>) -> Result<Settings, SettingsError>`

- [ ] **Step 1:** Write the failing tests.

```rust
fn reads_settings()
    // KRADIO_NAVIDROME_URL, KRADIO_NAVIDROME_USER, KRADIO_NAVIDROME_PASSWORD, KRADIO_BIND
fn bind_defaults_to_localhost()       // 127.0.0.1:7979
fn a_missing_setting_is_named()       // no password -> the error names KRADIO_NAVIDROME_PASSWORD
fn the_password_is_not_in_debug_output()
```

- [ ] **Step 2:** Run `cargo test -p bootstrap`. Expected: FAIL. Implement `Settings`, then expect 4 passed.
- [ ] **Step 3:** Write `main`: set up tracing, empty the folder `k-radio-songs` inside the system temporary folder, load all tracks, keep those from 1990 to 1999, build the pool, start the server. Implement `RandomPort` here with `rand`. On any startup error, print it and exit with a non-zero code.
- [ ] **Step 4:** Start it, with your Navidrome username in place of `YOUR_USER`:

```bash
export KRADIO_NAVIDROME_URL=https://navidrome.gabrielkaszewski.dev KRADIO_NAVIDROME_USER=YOUR_USER
export KRADIO_NAVIDROME_PASSWORD="$(security find-generic-password -s navidrome-api -w)"
cargo run --release
```

Expected: a log line saying how many songs were found, about 177.

- [ ] **Step 5:** Open `http://127.0.0.1:7979/listen/dev.mp3` in a browser. Expected: music, starting mid-song. Then run `pgrep -fl ffmpeg`, close the tab, wait 35 seconds and run it again. Expected: ffmpeg processes the first time, none the second.
- [ ] **Step 6:** Add the URL as a radio station in Feishin. Does it play, and does it show song titles?
- [ ] **Step 7:** Listen to at least five song changes. Then record ten minutes and look for gaps:

```bash
curl -s -m 600 http://127.0.0.1:7979/listen/dev.mp3 -o /tmp/k-radio.mp3
ffmpeg -hide_banner -i /tmp/k-radio.mp3 -af silencedetect=noise=-60dB:d=0.5 -f null - 2>&1 | grep silence_
```

Expected: silence only where the songs themselves fade out or begin quietly.

- [ ] **Step 8:** Write the `Dockerfile`, following K-Mood's Rust stages. Install `ffmpeg` and `ca-certificates` in the final image, and set `KRADIO_BIND=0.0.0.0:7979`. Build it, run it on the home server on the local network only, and note `docker stats` with one listener. Then try your phone and TV.
- [ ] **Step 9:** Write down what you found in `docs/findings-first-station.md`: Feishin titles, gaps, CPU use, and each device that did or did not work. Plan 2 starts from this.
- [ ] **Step 10:** `git add -A && git commit -m "feat: run the first station"`

---

## Snippets already tried

A throwaway version with generated tones was run before this plan was written. It covered the ffmpeg arguments, pacer, joining and stopping, and title weaving. A FLAC and an M4A joined with about 10 ms of silence between them, a second listener joined mid-song, and no ffmpeg was left after everyone had gone. The failure handling and the Subsonic adapter were not part of it.
