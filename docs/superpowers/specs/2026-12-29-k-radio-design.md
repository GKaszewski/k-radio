# K-Radio: design

Status: waiting for approval. No code exists yet.

Items marked **(call)** were chosen by the author of this document, not by the owner. Everything else was agreed in conversation or follows directly from it.

## Why

The owner has a large music library in Navidrome (about 7,000 songs) but little help rediscovering it. Choosing what to play is the problem. Radio solves that: pick a station, and it takes over. Feishin can play radio, but only from a URL you already have.

K-Radio turns a library you already own into radio stations that play on anything that can open a stream URL.

## Goals

- Create themed stations from your own library: a decade, a genre, an artist, a playlist, later a chart.
- A real broadcast. A station is always on, you join mid-song, and all your devices hear the same thing.
- Works in ordinary players (Feishin, phone, TV, browser) with existing standards.
- Songs you hear count as plays in Navidrome, which passes them on to ListenBrainz or Last.fm.
- Accounts from the start.
- Rust, hexagonal, DDD, least bloat.

## Non-goals

- Skipping, seeking or per-listener streams.
- Jingles, talk, news, schedule blocks, weighted rotation.
- Crossfades in the first version. The audio design must not rule them out.
- Storing or managing a music library.
- Sharing stations or libraries between accounts, beyond a share link.

## Anti-goals

It has failed, even if it works, if:

- it needs more than one container to run;
- it uses noticeable CPU while nobody listens;
- it changes the music files, or edits or deletes a playlist;
- listening on two devices counts a song twice;
- there are audible gaps or clicks at every song change.

## Approaches considered

| | How | Trade-off |
|---|---|---|
| **A. ffmpeg decodes, K-Radio joins (chosen)** | Each song is decoded to raw audio, joined, and fed to one encoder per active station | Continuous stream, any format, allows volume levelling and later crossfades. Needs ffmpeg and some CPU per active station |
| B. Navidrome converts, K-Radio forwards | MP3 from Navidrome is passed straight through | Smallest, but risks gaps between songs, allows no crossfades, and makes every music source do its own conversion |
| C. Liquidsoap and Icecast | K-Radio only chooses songs | Proven, but two more services and a second language |

The owner chose A because clean song changes matter most and the music source stays simple.

## Language

- **Station**: a name, a colour and rules, owned by one user.
- **Rules**: what a station may play, and how soon it may repeat.
- **Pool**: the songs that match a station's rules right now.
- **Airing**: one song on one station with a start time.
- **Timeline**: a station's airings in order.
- **Broadcast**: the live audio of a station that has listeners.
- **Listening link**: a secret URL that plays one station. Either *private* or *share*.
- **Play**: a song that was heard for long enough to count.
- **Library connection**: a user's link to their music source.

## Stations

### Choosing songs

1. **Play from**: the whole library, or any mix of artists and playlists. Several choices add up.
2. **Years** and **genres** narrow that down. Several genres mean any of them. With a year range set, songs without a year do not match.
3. **Never play** removes genres, artists or playlists, and always wins.

Genres are picked from those in the library and matched exactly, ignoring case **(call)**. Playlists, including Navidrome smart playlists, stay live and are only read. Songs are always shuffled.

### Spacing

Defaults: an artist not twice within 1 hour, a song not twice within 24 hours. Both are editable per station.

Small stations cannot honour these. The real 90s station, for example, has 138 songs and 9.8 hours of music. So the limits shrink **(call)**:

- song limit = the smaller of the chosen value and half the pool's total length;
- artist limit = the smaller of the chosen value and half of (number of artists x average song length), and zero for a single artist.

The next song is picked at random from those that pass both limits. If none pass, it is the one that aired longest ago. The same title by the same artist on two albums counts as one song for spacing **(call)**.

### Empty stations

A station cannot be created with an empty pool. If a pool becomes empty later, as "never heard" could, the current song finishes and the station goes off air. Its link answers 503 until songs match again, and the home page says so.

## Timeline

- Only the current and next airing are planned, plus enough history for spacing.
- With no listeners, the timeline moves on only when somebody asks what is on **(call)**. If it ended long ago, K-Radio places a new song so that "now" falls inside it. To anyone looking, the station was on all along, and an idle station costs nothing.
- During a broadcast the audio leads. File lengths in tags can be wrong, so an airing ends when its audio ends, and the next start time is corrected.
- Editing a station's rules lets the current song finish, then replans.

## Broadcast

1. The first listener starts the broadcast: find the current airing, fetch the song, start at the right position.
2. Each song is decoded to 44.1 kHz stereo raw audio, levelled, and written at real-time speed to one long-running encoder.
3. The next song is fetched and ready before the current one ends.
4. Every listener receives the same encoded bytes. A new listener first gets the last few seconds, so playback starts quickly. Devices are therefore a few seconds apart, not perfectly in sync.
5. Thirty seconds after the last listener leaves, the broadcast stops **(call)**.

**Format:** MP3, 192 kbps constant, 44.1 kHz stereo **(call)**: the safest choice for TVs and older players.

**Song titles:** sent as ICY metadata to players that ask for it. The web page gets them from the API instead, because browsers do not expose ICY.

**Temporary files:** the current and next song are held in a temporary folder while a station is live, then removed. Some formats cannot be decoded reliably from a pipe, and passing a Navidrome URL to ffmpeg would expose the login in the process list. The folder is emptied at startup.

**Volume (call):** only 783 of the owner's 7,027 songs carry a track gain, so tags alone are not enough. K-Radio uses the tag when there is one. Otherwise ffmpeg measures the song's loudness while it waits as the next song, and the result is remembered. A song that must start before it is measured, such as the first one after tuning in, gets a fixed reduction of 8 dB, close to the library's typical tagged value.

**Failures:** a song that cannot be fetched or decoded is skipped. After three in a row the station sends silence and retries with growing pauses, so players stay connected. A listener that stops reading is disconnected rather than slowing the others.

## Listening and plays

- Each station has a **private link**, which counts plays for its owner, and a **share link**, which counts for nobody.
- A link can only listen. Either can be replaced, which ends its current connections.
- Links look like `/listen/<secret>.mp3`. The web page plays the private link, so listening there counts too.
- A song counts when the owner has heard at least half of it or 4 minutes, whichever comes first. Songs under 30 seconds never count **(call)**.
- Overlapping devices are merged: heard time is the time at least one of the owner's private connections was open. One airing gives at most one play.
- A per-user **count my plays** switch turns this off. It is on by default.
- K-Radio only knows a device is connected, not that somebody is in the room.

When a song counts, the domain raises `SongHeard`. The play is saved first, then reported through Subsonic `scrobble` with the time listening began. Failed reports are retried with growing pauses, so an outage delays plays and does not lose them. If Navidrome accepts a play but its answer is lost, the retry can count it twice. That rare case is accepted.

## Library connection

- One Subsonic connection per user: address, username and password. It is tested before saving, and the password is stored encrypted.
- Private network addresses are allowed, since that is where home servers live.
- K-Radio keeps a small copy of song details (id, title, artist, album, year, genres, length, gain), not audio. It is needed because Subsonic cannot filter by these rules.
- The copy is refreshed hourly and on demand. Playlists used by stations are refreshed at most every 15 minutes, when a song is being chosen **(call)**.
- If a refresh fails, the last good copy stays in use.

### Showing stations in Navidrome

A per-user switch, **off by default**, adds the user's stations to Navidrome's radio list so they appear in Feishin.

- Everyone on that Navidrome server sees the list and could play the private links, which would count plays for the owner. The switch says so.
- Navidrome allows only admins to change this list. For other accounts the switch explains that and stays off.
- Navidrome does not return an id when a station is added, so K-Radio finds its entry by stream URL and remembers it.
- K-Radio changes only entries it created. Renaming a station, replacing its link, deleting it or turning the switch off updates them.

## Accounts

- Email and password, short-lived access tokens and refresh sessions, as in K-Mood.
- The first account can always be created. After that sign-up is closed unless enabled in the configuration.
- Users see only their own connection, stations and links. Another user's station answers "not found".

## Web page

Layouts were chosen from mockups, kept in `mockups/`. The colours there, other than station tiles having one, are not decided.

**Home: station wall** (`home-layout.html`, option A). Large tiles with name and current song, a New station button, and a player fixed at the bottom showing song, artist, station and progress. No skip button. Clicking a tile plays it.

**New or edit station: form with live preview** (`new-station.html`, option A). Fields: name, colour, play from, years, genres, never play, repeat limits. The mockup predates **Play from** and artists or playlists under **Never play**; both are part of the design. The preview updates as fields change and shows the number of songs, total length, five sample songs, and a warning when a limit has to shrink.

**Station menu** **(call)**: edit, copy private link, copy share link, replace a link, delete.

**Settings:** library connection and refresh, count my plays, show in Navidrome.

**First run:** create account, connect library, create a station.

It must work on a phone, by keyboard and with a screen reader.

## Charts: second step

Built after the first version works, behind its own port so other outside data can follow.

- A station can be narrowed to songs that appeared on the Billboard Hot 100, optionally only those that peaked at a given position or better.
- Source: the public archive `mhollingshead/billboard-hot-100`, which covers 1958 to now. It states no licence, so K-Radio must not bundle the data. It is downloaded at run time only if the feature is enabled in the configuration.
- Songs match on simplified title and main artist. In a trial, 1,074 songs in the owner's library matched. Some misses and false matches are expected.
- If the source disappears, stations keep the last downloaded copy.

## Architecture

One binary, one SQLite database, one container that includes ffmpeg. The binary also serves the web page.

```
crates/
  domain        station, pool, spacing, timeline, listening, accounts; ports
  application   use cases, and the broadcaster that runs live stations
  api-types     request and response types
  config        defaults, then file, then environment
  bootstrap     wiring and the binary
  adapters/
    auth        copied from K-Mood
    crypto      copied from K-Mood
    sqlite      persistence and the queue of unsent plays
    subsonic    catalogue, audio, play reports, station list
    ffmpeg      decoding and encoding
    http-axum   API, listening links, web page
    charts      second step
spa/            React, Tailwind and shadcn, as in the other projects
```

Code is copied from K-Mood rather than shared, so the projects can change independently. `CODE_STYLE.md` from K-Podcast applies.

Capability ports, besides the usual command and query ports:

| Port | Responsibility | First adapter |
|---|---|---|
| Music catalogue | list songs and playlists | subsonic |
| Song audio | fetch a song's audio | subsonic |
| Play report | report a heard song | subsonic |
| Station directory | add, update and remove public radio entries | subsonic |
| Audio engine | decode, measure loudness, level and encode | ffmpeg |
| Chart | list charted songs | charts, second step |

The domain has no knowledge of Subsonic, ffmpeg or HTTP. Song selection, spacing, timeline and the "heard" rule are pure functions of their input, a clock and a random source, so they can be tested without audio.

**Listening secrets:** K-Mood stores only a digest of its API tokens, so they can never be shown again. Listening links must be shown again and sent to Navidrome. K-Radio therefore stores a digest for lookup and an encrypted copy for display. Secrets are kept out of logs.

**Deployment:** the reverse proxy must not buffer or time out `/listen/`. K-Radio needs its public address in the configuration to build links.

## How we know it works

- A station plays for an hour in Feishin, a browser and VLC with no audible gap at song changes.
- A second device joining hears the same song, within a few seconds.
- With no listeners there is no ffmpeg process.
- Hearing most of a song on two devices adds exactly one play in Navidrome. Hearing 20 seconds adds none. The share link adds none.
- With Navidrome stopped, a heard song is reported after it returns.
- The 90s station never plays the same artist twice in a row.
- A song added to a playlist in Feishin enters a station using it within about 15 minutes.
- A second account cannot see or change the first account's stations.

Domain rules get unit tests; adapters get tests against recorded Subsonic answers and short generated audio files.

## Order of work

1. One hard-coded station playing continuously from Navidrome. This tests the riskiest part first.
2. Stations, rules, spacing and timeline, with storage.
3. Accounts, library connection and listening links.
4. Counting plays.
5. Web page.
6. Showing stations in Navidrome.
7. Charts.

The owner likes to write the code. The plan should offer steps and snippets to type, not a generated codebase.

## Left to the builder

Exact trait signatures, database schema, API routes, buffer sizes, retry timings, icons, and the final visual style within the chosen layouts.

## Not yet verified

- Whether Feishin shows ICY song titles, and how each TV or phone app handles the stream. Check in step 1.
- CPU use per live station on the home server. Measure in step 1.
