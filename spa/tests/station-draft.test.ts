import { describe, expect, it } from "vitest"
import { withBan, withoutBan } from "@/lib/never-play"
import { draftOf, problemWith } from "@/lib/station-draft"

const { rules } = draftOf()

describe("station form", () => {
  it("accepts open-ended years", () => {
    expect(problemWith(rules)).toBeNull()
    expect(problemWith({ ...rules, firstYear: 1990 })).toBeNull()
  })

  it("explains impossible years", () => {
    expect(problemWith({ ...rules, firstYear: 19 })).toBe("station.badYear")
    const backwards = { ...rules, firstYear: 2000, lastYear: 1990 }
    expect(problemWith(backwards)).toBe("station.backwardsYears")
  })

  it("checks chart months only when they are complete", () => {
    const summer = { ...rules, chartPeak: 100, chartFrom: "1998-06" }
    expect(problemWith(summer)).toBeNull()
    expect(problemWith({ ...summer, chartTo: "1998-08" })).toBeNull()
    expect(problemWith({ ...summer, chartTo: "1998-05" })).toBe(
      "chart.backwards"
    )
    expect(problemWith({ ...summer, chartTo: "19-08" })).toBe("chart.badYear")
  })

  it("bans an artist once and can take it back", () => {
    const once = withBan(rules, "R.E.M.")
    expect(withBan(once, "r.e.m.").neverPlay).toHaveLength(1)
    expect(withoutBan(once, "R.E.M.")).toEqual(rules)
    const genre = { kind: "genre" as const, value: "R.E.M." }
    const mixed = { ...rules, neverPlay: [genre] }
    expect(withoutBan(mixed, "R.E.M.").neverPlay).toEqual([genre])
  })
})
