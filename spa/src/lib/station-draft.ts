import type { Rules, Station, StationRequest } from "@/api/schema"

const NEW_STATION: StationRequest = {
  name: "",
  colour: "blue",
  rules: {
    playFrom: [],
    firstYear: null,
    lastYear: null,
    genres: [],
    neverPlay: [],
    artistRestMinutes: 60,
    songRestMinutes: 24 * 60,
    chartPeak: null,
    chartFrom: null,
    chartTo: null,
  },
}

export function draftOf(station?: Station): StationRequest {
  if (!station) return NEW_STATION
  const { name, colour, rules } = station
  return { name, colour, rules }
}

const isYear = (year: number | null) =>
  year === null || (year >= 1000 && year <= 9999)

type DraftProblem =
  | "station.badYear"
  | "station.backwardsYears"
  | "chart.badYear"
  | "chart.backwards"

export function problemWith(rules: Rules): DraftProblem | null {
  const { firstYear, lastYear } = rules
  if (!isYear(firstYear) || !isYear(lastYear)) {
    return "station.badYear"
  }
  if (firstYear !== null && lastYear !== null && firstYear > lastYear) {
    return "station.backwardsYears"
  }
  return problemWithChart(rules)
}

const CHART_MONTH = /^[1-9]\d{3}-\d{2}$/

function problemWithChart({ chartFrom, chartTo }: Rules): DraftProblem | null {
  if ([chartFrom, chartTo].some((at) => at && !CHART_MONTH.test(at))) {
    return "chart.badYear"
  }
  if (chartFrom && chartTo && chartFrom > chartTo) {
    return "chart.backwards"
  }
  return null
}
