export const LANGUAGES = { en: "English", pl: "Polski" } as const

export type Language = keyof typeof LANGUAGES

export const FALLBACK: Language = "en"
function isLanguage(code: string): code is Language {
  return code in LANGUAGES
}

export function preferredLanguage(wanted: readonly string[]): Language {
  return (
    wanted
      .map((locale) => locale.toLowerCase().split("-")[0])
      .find(isLanguage) ?? FALLBACK
  )
}
