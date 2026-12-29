export const STATION_COLOURS = {
  red: "from-red-500/80 to-red-900/80",
  orange: "from-orange-500/80 to-orange-900/80",
  yellow: "from-yellow-600/80 to-yellow-900/80",
  green: "from-green-600/80 to-green-900/80",
  teal: "from-teal-500/80 to-teal-900/80",
  blue: "from-blue-500/80 to-blue-900/80",
  purple: "from-purple-500/80 to-purple-900/80",
  pink: "from-pink-500/80 to-pink-900/80",
} as const

export type StationColour = keyof typeof STATION_COLOURS

function isStationColour(colour: string): colour is StationColour {
  return colour in STATION_COLOURS
}

export function gradientOf(colour: string): string {
  return STATION_COLOURS[isStationColour(colour) ? colour : "blue"]
}
