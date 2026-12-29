import { describe, expect, it } from "vitest"
import type { Station } from "@/api/schema"
import { millisecondsUntilNextSong, progressOf } from "@/lib/on-air"

const START = Date.parse("2026-12-29T12:00:00Z")
const onAir = {
  trackId: "1",
  leadArtist: "Sixpence None the Richer",
  title: "Kiss Me",
  artist: "Sixpence None the Richer",
  album: "",
  startsAt: "2026-12-29T12:00:00Z",
  durationSeconds: 200,
}
const station = { onAir } as Station

describe("on air", () => {
  it("shows how much of the song has played", () => {
    expect(progressOf(onAir, START + 50_000)).toBe(0.25)
    expect(progressOf(onAir, START - 5_000)).toBe(0)
    expect(progressOf(onAir, START + 999_000)).toBe(1)
  })

  it("asks again soon after the song ends, within limits", () => {
    expect(millisecondsUntilNextSong([station], START + 190_000)).toBe(11_000)
    expect(millisecondsUntilNextSong([station], START)).toBe(30_000)
    expect(millisecondsUntilNextSong([station], START + 300_000)).toBe(5_000)
    expect(millisecondsUntilNextSong([], START)).toBe(30_000)
  })
})
