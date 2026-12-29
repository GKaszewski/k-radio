import type { Rules } from "@/api/schema"

const sameName = (a: string, b: string) =>
  a.trim().toLowerCase() === b.trim().toLowerCase()

export function withoutBan(rules: Rules, artist: string): Rules {
  return {
    ...rules,
    neverPlay: rules.neverPlay.filter(
      ({ kind, value }) => kind !== "artist" || !sameName(value, artist)
    ),
  }
}

export function withBan(rules: Rules, artist: string): Rules {
  const { neverPlay } = withoutBan(rules, artist)
  return {
    ...rules,
    neverPlay: [...neverPlay, { kind: "artist", value: artist }],
  }
}
