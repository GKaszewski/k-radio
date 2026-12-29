import { useTranslation } from "react-i18next"
import type { ReactNode } from "react"
import { useMemo, useState } from "react"
import { Link } from "@tanstack/react-router"
import { ChartFields } from "./chart-fields"
import { ColourPicker } from "./colour-picker"
import { NumberField } from "./number-field"
import { SelectorPicker } from "./selector-picker"
import { SongCount, StationPreview } from "./station-preview"
import type { Choice } from "./selector-picker"
import type { RuleOptions, Rules, Station, StationRequest } from "@/api/schema"
import { FormError } from "@/components/auth/form-error"
import { Button } from "@/components/ui/button"
import { Card, CardContent } from "@/components/ui/card"
import { Field, FieldLabel } from "@/components/ui/field"
import { Input } from "@/components/ui/input"
import { buttonLook } from "@/lib/button-style"
import { draftOf, problemWith } from "@/lib/station-draft"

const MINUTES_PER_HOUR = 60
const LONGEST_REST_HOURS = 7 * 24

interface StationFormProps {
  station?: Station
  options: RuleOptions
  isSaving: boolean
  error: unknown
  onSave: (request: StationRequest) => void
}

function choicesFrom(options: RuleOptions) {
  const artists = options.artists.map((name): Choice => ({
    kind: "artist",
    value: name,
    label: name,
  }))
  const playlists = options.playlists.map(({ id, name }): Choice => ({
    kind: "playlist",
    value: id,
    label: name,
  }))
  const genres = options.genres.map((name): Choice => ({
    kind: "genre",
    value: name,
    label: name,
  }))
  return {
    sources: [...playlists, ...artists],
    genres,
    exclusions: [...genres, ...playlists, ...artists],
  }
}

export function StationForm(props: StationFormProps) {
  const { t } = useTranslation()
  const { station, options, isSaving, error, onSave } = props
  const [draft, setDraft] = useState(() => draftOf(station))
  const choices = useMemo(() => choicesFrom(options), [options])
  const { name, colour, rules } = draft
  const problem = problemWith(rules)

  const setRules = (change: Partial<Rules>) =>
    setDraft((current) => ({
      ...current,
      rules: { ...current.rules, ...change },
    }))

  return (
    <div className="grid gap-6 lg:grid-cols-2">
      <Card>
        <CardContent>
          <form
            className="flex flex-col gap-6"
            onSubmit={(event) => {
              event.preventDefault()
              onSave(draft)
            }}
          >
            <Field>
              <FieldLabel htmlFor="name">{t("station.name")}</FieldLabel>
              <Input
                id="name"
                value={name}
                maxLength={60}
                required
                onChange={(event) =>
                  setDraft({ ...draft, name: event.target.value })
                }
              />
            </Field>

            <ColourPicker
              value={colour}
              onChange={(chosen) => setDraft({ ...draft, colour: chosen })}
            />

            <Field>
              <FieldLabel htmlFor="play-from">
                {t("station.playFrom")}
              </FieldLabel>
              <SelectorPicker
                id="play-from"
                choices={choices.sources}
                value={rules.playFrom}
                placeholder={t("station.playFromHint")}
                onChange={(playFrom) => setRules({ playFrom })}
              />
            </Field>

            <Field>
              <FieldLabel htmlFor="first-year">{t("station.years")}</FieldLabel>
              <div className="flex items-center gap-3">
                <NumberField
                  id="first-year"
                  label={t("station.firstYear")}
                  placeholder={t("common.any")}
                  max={9999}
                  value={rules.firstYear}
                  onChange={(year) =>
                    setRules({ firstYear: year && Math.trunc(year) })
                  }
                />
                {t("common.to")}
                <NumberField
                  id="last-year"
                  label={t("station.lastYear")}
                  placeholder={t("common.any")}
                  max={9999}
                  value={rules.lastYear}
                  onChange={(year) =>
                    setRules({ lastYear: year && Math.trunc(year) })
                  }
                />
              </div>
            </Field>

            <Field>
              <FieldLabel htmlFor="genres">{t("station.genres")}</FieldLabel>
              <SelectorPicker
                id="genres"
                choices={choices.genres}
                value={rules.genres.map((value) => ({ kind: "genre", value }))}
                placeholder={t("station.anyGenre")}
                onChange={(genres) =>
                  setRules({ genres: genres.map(({ value }) => value) })
                }
              />
            </Field>

            {options.hasCharts && (
              <ChartFields rules={rules} onChange={setRules} />
            )}

            <Field>
              <FieldLabel htmlFor="never-play">
                {t("station.neverPlay")}
              </FieldLabel>
              <SelectorPicker
                id="never-play"
                choices={choices.exclusions}
                value={rules.neverPlay}
                placeholder={t("station.neverPlayHint")}
                onChange={(neverPlay) => setRules({ neverPlay })}
              />
            </Field>

            <Field>
              <FieldLabel htmlFor="artist-rest">{t("station.rest")}</FieldLabel>
              <div className="flex flex-wrap items-center gap-3">
                <RestField text={t("station.restArtist")}>
                  <NumberField
                    id="artist-rest"
                    label={t("station.restArtistLabel")}
                    max={LONGEST_REST_HOURS}
                    value={rules.artistRestMinutes / MINUTES_PER_HOUR}
                    onChange={(hours) =>
                      setRules({
                        artistRestMinutes: Math.round(
                          (hours ?? 0) * MINUTES_PER_HOUR
                        ),
                      })
                    }
                  />
                </RestField>
                <RestField text={t("station.restSong")}>
                  <NumberField
                    id="song-rest"
                    label={t("station.restSongLabel")}
                    max={LONGEST_REST_HOURS}
                    value={rules.songRestMinutes / MINUTES_PER_HOUR}
                    onChange={(hours) =>
                      setRules({
                        songRestMinutes: Math.round(
                          (hours ?? 0) * MINUTES_PER_HOUR
                        ),
                      })
                    }
                  />
                </RestField>
              </div>
            </Field>

            {problem && (
              <p role="alert" className="text-sm">
                {t(problem)}
              </p>
            )}
            <SongCount rules={rules} />
            <FormError error={error} />

            <div className="flex gap-3">
              <Button type="submit" size="lg" disabled={isSaving || !!problem}>
                {station ? t("common.save") : t("station.create")}
              </Button>
              <Link
                to="/"
                className={buttonLook({ variant: "ghost", size: "lg" })}
              >
                {t("common.cancel")}
              </Link>
            </div>
          </form>
        </CardContent>
      </Card>

      <Card className="self-start lg:sticky lg:top-6">
        <CardContent>
          <StationPreview name={name} colour={colour} rules={rules} />
        </CardContent>
      </Card>
    </div>
  )
}

function RestField({ text, children }: { text: string; children: ReactNode }) {
  return (
    <div className="flex items-center gap-3">
      <span aria-hidden="true">{text}</span>
      {children}
    </div>
  )
}
