import { useTranslation } from "react-i18next"
import { useState } from "react"
import type { Library } from "@/api/schema"
import { FormError } from "@/components/auth/form-error"
import { Button } from "@/components/ui/button"
import { Field, FieldLabel } from "@/components/ui/field"
import { Input } from "@/components/ui/input"
import { useConnectLibrary } from "@/hooks/use-library"

export function ConnectLibraryForm({ library }: { library?: Library }) {
  const { t } = useTranslation()
  const [address, setAddress] = useState(library?.address ?? "")
  const [username, setUsername] = useState(library?.username ?? "")
  const [password, setPassword] = useState("")
  const connect = useConnectLibrary()

  return (
    <form
      className="flex flex-col gap-4"
      onSubmit={(event) => {
        event.preventDefault()
        connect.mutate(
          { address, username, password },
          { onSuccess: () => setPassword("") }
        )
      }}
    >
      <Field>
        <FieldLabel htmlFor="library-address">
          {t("library.address")}
        </FieldLabel>
        <Input
          id="library-address"
          type="url"
          placeholder="https://music.example.com"
          value={address}
          onChange={(event) => setAddress(event.target.value)}
          required
        />
      </Field>
      <Field>
        <FieldLabel htmlFor="library-username">
          {t("common.username")}
        </FieldLabel>
        <Input
          id="library-username"
          autoCapitalize="none"
          autoCorrect="off"
          spellCheck={false}
          value={username}
          onChange={(event) => setUsername(event.target.value)}
          autoComplete="off"
          required
        />
      </Field>
      <Field>
        <FieldLabel htmlFor="library-password">
          {t("common.password")}
        </FieldLabel>
        <Input
          id="library-password"
          type="password"
          value={password}
          onChange={(event) => setPassword(event.target.value)}
          autoComplete="off"
          required
        />
      </Field>
      <FormError error={connect.error} />
      <Button type="submit" disabled={connect.isPending} className="self-start">
        {connect.isPending ? t("library.reading") : t("library.connect")}
      </Button>
    </form>
  )
}
