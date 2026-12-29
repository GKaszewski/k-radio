import { execFileSync } from "node:child_process"
import { createInstance } from "i18next"
import { describe, expect, it } from "vitest"
import { preferredLanguage } from "@/lib/language"
import { lengthInWords } from "@/lib/length"
import { SERVER_MESSAGES } from "@/lib/server-messages"
import en from "@/locales/en.json"
import pl from "@/locales/pl.json"

type Texts = { [key: string]: string | Texts }

const POLISH_PLURALS = ["one", "few", "many", "other"]
const PLURAL = /_(one|few|many|other)$/

function flat(texts: Texts, prefix = ""): [string, string][] {
  return Object.entries(texts).flatMap(([key, text]) =>
    typeof text === "string"
      ? [[prefix + key, text] as [string, string]]
      : flat(text, `${prefix}${key}.`)
  )
}

const slotsIn = (text: string) => (text.match(/{{.*?}}/g) ?? []).sort()
const english = new Map(flat(en))
const polish = new Map(flat(pl))

describe("translations", () => {
  it("has every text in both languages", () => {
    const names = (texts: Map<string, string>) =>
      [
        ...new Set([...texts.keys()].map((key) => key.replace(PLURAL, ""))),
      ].sort()
    expect(names(polish)).toEqual(names(english))
  })

  it("has every Polish plural", () => {
    for (const key of english.keys()) {
      if (!key.endsWith("_one")) continue
      for (const form of POLISH_PLURALS) {
        expect(polish.has(key.replace(PLURAL, `_${form}`)), key).toBe(true)
      }
    }
  })

  it("fills the same slots in both languages", () => {
    for (const [key, text] of polish) {
      if (key === "errors.other") continue
      const source =
        english.get(key) ?? english.get(key.replace(PLURAL, "_other"))
      expect(slotsIn(text), key).toEqual(slotsIn(source ?? ""))
    }
  })

  it("knows the words the server really uses", () => {
    const missing = SERVER_MESSAGES.filter(([words]) => {
      try {
        execFileSync("grep", ["-rqF", "--include=*.rs", words, "../crates"])
        return false
      } catch {
        return true
      }
    })
    expect(missing).toEqual([])
  })

  it("counts songs and hours in each language", async () => {
    const i18n = createInstance()
    await i18n.init({
      resources: { en: { translation: en }, pl: { translation: pl } },
      lng: "en",
    })
    const inEnglish = i18n.getFixedT("en")
    const inPolish = i18n.getFixedT("pl")

    expect(lengthInWords(35 * 60, inEnglish)).toBe("35 min")
    expect(lengthInWords(35_280, inEnglish)).toBe("9.8 hours")
    expect(lengthInWords(35_280, inPolish)).toBe("9,8 godz.")
    expect(inEnglish("preview.songs", { count: 1 })).toBe("1 song")
    expect(
      [1, 3, 5, 22].map((count) => inPolish("preview.songs", { count }))
    ).toEqual(["1 piosenka", "3 piosenki", "5 piosenek", "22 piosenki"])
  })

  it("picks the first language it knows", () => {
    expect(preferredLanguage(["de-DE", "pl-PL", "en-US"])).toBe("pl")
    expect(preferredLanguage(["", "de"])).toBe("en")
  })
})
