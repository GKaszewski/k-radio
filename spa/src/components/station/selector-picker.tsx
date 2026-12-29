import { useTranslation } from "react-i18next"
import type { Selector } from "@/api/schema"
import {
  Combobox,
  ComboboxChip,
  ComboboxChips,
  ComboboxChipsInput,
  ComboboxContent,
  ComboboxEmpty,
  ComboboxItem,
  ComboboxList,
  ComboboxValue,
  useComboboxAnchor,
} from "@/components/ui/combobox"

const MOST_SHOWN = 60

export interface Choice extends Selector {
  label: string
}

interface SelectorPickerProps {
  id: string
  choices: Choice[]
  value: Selector[]
  placeholder: string
  onChange: (value: Selector[]) => void
}

const isSame = (a: Selector, b: Selector) =>
  a.kind === b.kind && a.value === b.value

export function SelectorPicker(props: SelectorPickerProps) {
  const { t } = useTranslation()
  const { id, choices, value, placeholder, onChange } = props
  const anchor = useComboboxAnchor()
  const chosen = value.map(
    (selector): Choice =>
      choices.find((choice) => isSame(choice, selector)) ?? {
        ...selector,
        label:
          selector.kind === "playlist" ? t("kinds.playlist") : selector.value,
      }
  )

  return (
    <Combobox
      multiple
      items={choices}
      limit={MOST_SHOWN}
      value={chosen}
      itemToStringLabel={(choice: Choice) => choice.label}
      isItemEqualToValue={isSame}
      onValueChange={(next: Choice[]) =>
        onChange(
          next.map(({ kind, value: chosenValue }) => ({
            kind,
            value: chosenValue,
          }))
        )
      }
    >
      <ComboboxChips ref={anchor}>
        <ComboboxValue>
          {(shown: Choice[]) =>
            shown.map((choice) => (
              <ComboboxChip key={`${choice.kind}:${choice.value}`}>
                {choice.label}
              </ComboboxChip>
            ))
          }
        </ComboboxValue>
        <ComboboxChipsInput
          id={id}
          placeholder={value.length === 0 ? placeholder : t("station.add")}
        />
      </ComboboxChips>
      <ComboboxContent anchor={anchor}>
        <ComboboxEmpty>{t("station.nothingFound")}</ComboboxEmpty>
        <ComboboxList>
          {(choice: Choice) => (
            <ComboboxItem key={`${choice.kind}:${choice.value}`} value={choice}>
              <span className="truncate">{choice.label}</span>
              <span className="ml-auto pr-6 text-xs text-muted-foreground">
                {t(`kinds.${choice.kind}`)}
              </span>
            </ComboboxItem>
          )}
        </ComboboxList>
      </ComboboxContent>
    </Combobox>
  )
}
