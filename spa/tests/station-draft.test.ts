import { describe, expect, it } from "vitest"
import { lengthInWords } from "@/lib/length"
import { withBan, withoutBan } from "@/lib/never-play"
import { draftOf, problemWith } from "@/lib/station-draft"

const { rules } = draftOf()

describe("station form", () => {
  it("accepts open-ended years", () => {
    expect(problemWith(rules)).toBeNull()
    expect(problemWith({ ...rules, firstYear: 1990 })).toBeNull()
  })

  it("explains impossible years", () => {
    expect(problemWith({ ...rules, firstYear: 19 })).toMatch(/four digits/)
    const backwards = { ...rules, firstYear: 2000, lastYear: 1990 }
    expect(problemWith(backwards)).toMatch(/after/)
  })

  it("checks chart months only when they are complete", () => {
    const summer = { ...rules, chartPeak: 100, chartFrom: "1998-06" }
    expect(problemWith(summer)).toBeNull()
    expect(problemWith({ ...summer, chartTo: "1998-08" })).toBeNull()
    expect(problemWith({ ...summer, chartTo: "1998-05" })).toMatch(/after/)
    expect(problemWith({ ...summer, chartTo: "19-08" })).toMatch(/four/)
  })

  it("bans an artist once and can take it back", () => {
    const once = withBan(rules, "R.E.M.")
    expect(withBan(once, "r.e.m.").neverPlay).toHaveLength(1)
    expect(withoutBan(once, "R.E.M.")).toEqual(rules)
    const genre = { kind: "genre" as const, value: "R.E.M." }
    const mixed = { ...rules, neverPlay: [genre] }
    expect(withoutBan(mixed, "R.E.M.").neverPlay).toEqual([genre])
  })

  it("writes lengths the way people say them", () => {
    expect(lengthInWords(35 * 60)).toBe("35 min")
    expect(lengthInWords(35_280)).toBe("9.8 hours")
    expect(lengthInWords(175_320)).toBe("49 hours")
  })
})
