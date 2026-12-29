import { useMemo, useState } from "react"
import { Link } from "@tanstack/react-router"
import { ColourPicker } from "./colour-picker"
import { NumberField } from "./number-field"
import { SelectorPicker } from "./selector-picker"
import { StationPreview } from "./station-preview"
import type { Choice } from "./selector-picker"
import type { RuleOptions, Rules, Station, StationRequest } from "@/api/schema"
import { FormError } from "@/components/auth/form-error"
import { Button } from "@/components/ui/button"
import { Card, CardContent } from "@/components/ui/card"
import { Field, FieldDescription, FieldLabel } from "@/components/ui/field"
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
              <FieldLabel htmlFor="name">Name</FieldLabel>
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
              <FieldLabel htmlFor="play-from">Play from</FieldLabel>
              <SelectorPicker
                id="play-from"
                choices={choices.sources}
                value={rules.playFrom}
                placeholder="Whole library, or choose artists and playlists"
                onChange={(playFrom) => setRules({ playFrom })}
              />
            </Field>

            <Field>
              <FieldLabel htmlFor="first-year">Years</FieldLabel>
              <div className="flex items-center gap-3">
                <NumberField
                  id="first-year"
                  label="First year"
                  placeholder="Any"
                  max={9999}
                  value={rules.firstYear}
                  onChange={(year) =>
                    setRules({ firstYear: year && Math.trunc(year) })
                  }
                />
                to
                <NumberField
                  id="last-year"
                  label="Last year"
                  placeholder="Any"
                  max={9999}
                  value={rules.lastYear}
                  onChange={(year) =>
                    setRules({ lastYear: year && Math.trunc(year) })
                  }
                />
              </div>
              {problem && (
                <p role="alert" className="text-sm">
                  {problem}
                </p>
              )}
            </Field>

            <Field>
              <FieldLabel htmlFor="genres">Genres</FieldLabel>
              <SelectorPicker
                id="genres"
                choices={choices.genres}
                value={rules.genres.map((value) => ({ kind: "genre", value }))}
                placeholder="Any genre"
                onChange={(genres) =>
                  setRules({ genres: genres.map(({ value }) => value) })
                }
              />
            </Field>

            {options.hasCharts && (
              <Field>
                <FieldLabel htmlFor="chart-peak">
                  Billboard Hot 100, best position
                </FieldLabel>
                <NumberField
                  id="chart-peak"
                  label="Best chart position"
                  placeholder="Off"
                  max={100}
                  value={rules.chartPeak}
                  onChange={(peak) =>
                    setRules({ chartPeak: peak ? Math.ceil(peak) : null })
                  }
                />
                <FieldDescription>
                  100 plays every hit, 10 only top ten hits. Leave it empty to
                  ignore the charts.
                </FieldDescription>
              </Field>
            )}

            <Field>
              <FieldLabel htmlFor="never-play">Never play</FieldLabel>
              <SelectorPicker
                id="never-play"
                choices={choices.exclusions}
                value={rules.neverPlay}
                placeholder="Genres, artists or playlists"
                onChange={(neverPlay) => setRules({ neverPlay })}
              />
            </Field>

            <Field>
              <FieldLabel htmlFor="artist-rest">
                Hours before repeating
              </FieldLabel>
              <div className="flex flex-wrap items-center gap-3">
                an artist
                <NumberField
                  id="artist-rest"
                  label="Hours before repeating an artist"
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
                a song
                <NumberField
                  id="song-rest"
                  label="Hours before repeating a song"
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
              </div>
            </Field>

            <FormError error={error} />

            <div className="flex gap-3">
              <Button type="submit" size="lg" disabled={isSaving || !!problem}>
                {station ? "Save" : "Create station"}
              </Button>
              <Link
                to="/"
                className={buttonLook({ variant: "ghost", size: "lg" })}
              >
                Cancel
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
