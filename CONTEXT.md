# K-Radio

The words this project uses, in code and in the web app.

- **Library**: the user's own music server (Navidrome or another Subsonic server). K-Radio never changes a file. It only writes plays, favourites and, when asked, the radio list.
- **Track**: one song in the library, as last read.
- **Station**: a name, a colour and rules. Always on the air, even when nobody listens.
- **Rules**: what a station may play: sources, years, genres, exclusions, a chart position and how long songs and artists rest.
- **Pool**: every track that matches a station's rules right now.
- **Repeat limits**: how long a song or artist really rests. Shorter than the rules ask for when the pool is small.
- **Timeline**: what a station plays and when. Worked out only when someone looks or listens.
- **Airing**: one track on one station, with its start time.
- **Broadcast**: a running stream of one station. It starts with the first listener and stops shortly after the last one leaves.
- **Listening link**: the secret address of a station. A **private** link counts plays for the owner; a **share** link counts for nobody.
- **Play**: a song the owner heard for long enough to report to the library.
- **Chart**: an outside list of hits. It can narrow a pool, never add songs to the library.
- **Chart period**: the months a chart rule looks at. Without one, any time counts.
- **History**: the airings of a station from the last 8 days, newest first. Time when nobody listened or looked leaves a gap.
- **Favourite**: a track the owner starred in the library. K-Radio stores no favourites itself.
