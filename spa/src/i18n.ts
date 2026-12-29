import i18n from "i18next"
import { initReactI18next } from "react-i18next"
import en from "./locales/en.json"
import pl from "./locales/pl.json"
import { FALLBACK, preferredLanguage } from "@/lib/language"
import type { Language } from "@/lib/language"

const LANGUAGE_KEY = "k-radio.language"

export function chooseLanguage(language: Language): void {
  localStorage.setItem(LANGUAGE_KEY, language)
  void i18n.changeLanguage(language)
}

i18n.on("languageChanged", (language) => {
  document.documentElement.lang = language
})

void i18n.use(initReactI18next).init({
  resources: { en: { translation: en }, pl: { translation: pl } },
  lng: preferredLanguage([
    localStorage.getItem(LANGUAGE_KEY) ?? "",
    ...navigator.languages,
  ]),
  fallbackLng: FALLBACK,
  initAsync: false,
  interpolation: { escapeValue: false },
})

export default i18n
