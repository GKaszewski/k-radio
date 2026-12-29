import { describe, expect, it } from "vitest"
import { lengthInWords } from "@/lib/length"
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

  it("writes lengths the way people say them", () => {
    expect(lengthInWords(35 * 60)).toBe("35 min")
    expect(lengthInWords(35_280)).toBe("9.8 hours")
    expect(lengthInWords(175_320)).toBe("49 hours")
  })
})
