import { useTranslation } from "react-i18next"
import { Card, CardContent } from "@/components/ui/card"
import { Label } from "@/components/ui/label"
import { NativeSelect } from "@/components/ui/native-select"
import { chooseLanguage } from "@/i18n"
import { LANGUAGES } from "@/lib/language"
import type { Language } from "@/lib/language"

export function LanguageCard() {
  const { t, i18n } = useTranslation()

  return (
    <Card>
      <CardContent className="flex items-center justify-between gap-6">
        <Label htmlFor="language">{t("settings.language")}</Label>
        <NativeSelect
          id="language"
          value={i18n.language}
          onChange={(event) => chooseLanguage(event.target.value as Language)}
        >
          {Object.entries(LANGUAGES).map(([code, name]) => (
            <option key={code} value={code} lang={code}>
              {name}
            </option>
          ))}
        </NativeSelect>
      </CardContent>
    </Card>
  )
}
