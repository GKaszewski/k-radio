import { useCallback, useEffect, useMemo, useRef, useState } from "react"
import type { ReactNode } from "react"
import { PlayerContext } from "./player-context"
import type { PlayerStatus } from "./player-context"
import { useStations } from "@/hooks/use-stations"

const RETRY_AFTER_MS = 3_000
const MOST_RETRIES = 5

function streamPath(privateUrl: string): string {
  return new URL(privateUrl, window.location.href).pathname
}

export function PlayerProvider({ children }: { children: ReactNode }) {
  const audio = useRef<HTMLAudioElement>(null)
  const retries = useRef(0)
  const retryTimer = useRef<number>(undefined)
  const [stationId, setStationId] = useState<string | null>(null)
  const [status, setStatus] = useState<PlayerStatus>("stopped")
  const { data: stations } = useStations()
  const station = stations?.find(({ id }) => id === stationId) ?? null
  const source = station?.privateUrl && streamPath(station.privateUrl)

  const tuneIn = useCallback((path: string) => {
    const element = audio.current
    if (!element) return
    window.clearTimeout(retryTimer.current)
    setStatus("connecting")
    element.src = path
    element.play().catch((error: unknown) => {
      if (error instanceof DOMException && error.name === "NotAllowedError") {
        setStatus("failed")
      }
    })
  }, [])

  const silence = useCallback(() => {
    const element = audio.current
    if (!element) return
    window.clearTimeout(retryTimer.current)
    element.pause()
    element.removeAttribute("src")
    element.load()
  }, [])

  const stop = useCallback(() => {
    silence()
    setStatus("stopped")
  }, [silence])

  const play = useCallback(
    (id: string) => {
      const chosen = stations?.find((candidate) => candidate.id === id)
      if (!chosen?.privateUrl) return
      retries.current = 0
      setStationId(id)
      tuneIn(streamPath(chosen.privateUrl))
    },
    [stations, tuneIn]
  )

  useEffect(() => () => window.clearTimeout(retryTimer.current), [])

  const isWanted = status === "connecting" || status === "playing"

  useEffect(() => {
    if (isWanted && stations && !station) stop()
  }, [isWanted, stations, station, stop])

  const handleLost = () => {
    if (!isWanted || !source) return
    if (retries.current >= MOST_RETRIES) {
      silence()
      setStatus("failed")
      return
    }
    retries.current += 1
    setStatus("connecting")
    window.clearTimeout(retryTimer.current)
    retryTimer.current = window.setTimeout(() => tuneIn(source), RETRY_AFTER_MS)
  }

  const title = station?.onAir?.title
  const artist = station?.onAir?.artist
  const stationName = station?.name

  useEffect(() => {
    if (!("mediaSession" in navigator) || !stationName) return
    navigator.mediaSession.metadata = new MediaMetadata({
      title: title ?? stationName,
      artist: artist ?? "K-Radio",
      album: stationName,
      artwork: [{ src: "/logo512.png", sizes: "512x512", type: "image/png" }],
    })
  }, [title, artist, stationName])

  useEffect(() => {
    if (!("mediaSession" in navigator) || !stationId) return
    const { mediaSession } = navigator
    mediaSession.setActionHandler("play", () => play(stationId))
    mediaSession.setActionHandler("pause", stop)
    mediaSession.setActionHandler("stop", stop)
  }, [stationId, play, stop])

  const player = useMemo(
    () => ({ station, status, play, stop }),
    [station, status, play, stop]
  )

  return (
    <PlayerContext value={player}>
      {children}
      <audio
        ref={audio}
        preload="none"
        onPlaying={() => {
          retries.current = 0
          setStatus("playing")
        }}
        onPause={() => {
          if (status === "playing" && !audio.current?.ended) stop()
        }}
        onEnded={handleLost}
        onError={handleLost}
      />
    </PlayerContext>
  )
}
