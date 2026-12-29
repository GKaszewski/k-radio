# K-Radio

Radio stations from your own music library. Connect Navidrome (or any other Subsonic server), describe a station ("the 90s", "rock", "this playlist"), and play it anywhere that accepts a stream address.

It is a real broadcast: everyone who tunes in hears the same moment of the same song, and there is no skip button.

## Run it

You need two secrets:

```bash
openssl rand -hex 32     # auth.jwt_secret
openssl rand -base64 32  # storage.credential_encryption_key
```

Copy `config.example.toml` to `config.toml`, fill them in, and set `server.public_url` to the address your players will use.

With Docker, the image already contains ffmpeg:

```bash
docker build -t k-radio .
docker run -p 3000:3000 -v k-radio-data:/data -v ./config.toml:/data/config.toml:ro k-radio
```

Without Docker you need Rust, bun and ffmpeg:

```bash
make run
```

Open the web page, create the first account (sign-up closes after it), connect your library, and make a station.

## Listen

Each station has two links in its menu:

- **Private link**: for your own players. Songs you hear count as plays in your library.
- **Share link**: for other people. It counts for nobody.

Both are plain MP3 streams at 192 kbit/s, so VLC, car radios, TVs and phones can play them. Anyone with a link can listen, so treat the private one like a password. You can replace either link at any time.

To see your stations in Feishin and other Navidrome apps, turn on **Show my stations in Navidrome** in the settings. This needs a Navidrome admin account.

## Behind a proxy

Turn off response buffering for `/listen/`, and do not log its full addresses: they contain the secret.

## Develop

```bash
make dev                  # the server on port 3000, needs config.toml
cd spa && bun run dev     # the web page on port 5173
make check                # everything CI checks
```

`CONTEXT.md` explains the words used in the code, `CODE_STYLE.md` the style, and `docs/` has the design. The API is described at `/docs` on a running server.
