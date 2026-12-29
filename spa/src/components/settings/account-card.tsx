import { useTranslation } from "react-i18next"
import { useState } from "react"
import { FormError } from "@/components/auth/form-error"
import {
  PasswordStrength,
  isStrongEnough,
} from "@/components/auth/password-strength"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card"
import { Field, FieldLabel } from "@/components/ui/field"
import { Input } from "@/components/ui/input"
import { useAuth, useChangePassword, useLogout } from "@/hooks/use-auth"

export function AccountCard() {
  const { t } = useTranslation()
  const [currentPassword, setCurrentPassword] = useState("")
  const [newPassword, setNewPassword] = useState("")
  const { user } = useAuth()
  const logout = useLogout()
  const changePassword = useChangePassword()

  return (
    <Card>
      <CardHeader>
        <CardTitle>{t("settings.account")}</CardTitle>
      </CardHeader>
      <CardContent className="flex flex-col gap-6">
        <div className="flex items-center justify-between gap-3">
          <p className="truncate text-sm">
            {user && t("settings.signedInAs", { name: user.username })}
          </p>
          <Button
            variant="outline"
            disabled={logout.isPending}
            onClick={() => logout.mutate()}
          >
            {t("settings.signOut")}
          </Button>
        </div>
        <form
          className="flex flex-col gap-4"
          onSubmit={(event) => {
            event.preventDefault()
            changePassword.mutate({ currentPassword, newPassword })
          }}
        >
          <Field>
            <FieldLabel htmlFor="current-password">
              {t("settings.currentPassword")}
            </FieldLabel>
            <Input
              id="current-password"
              type="password"
              autoComplete="current-password"
              value={currentPassword}
              onChange={(event) => setCurrentPassword(event.target.value)}
              required
            />
          </Field>
          <Field>
            <FieldLabel htmlFor="new-password">
              {t("settings.newPassword")}
            </FieldLabel>
            <Input
              id="new-password"
              type="password"
              autoComplete="new-password"
              aria-describedby="password-strength"
              value={newPassword}
              onChange={(event) => setNewPassword(event.target.value)}
              required
            />
            <PasswordStrength password={newPassword} />
          </Field>
          <FormError error={changePassword.error} />
          <Button
            type="submit"
            variant="outline"
            className="self-start"
            disabled={changePassword.isPending || !isStrongEnough(newPassword)}
          >
            {t("settings.changePassword")}
          </Button>
        </form>
      </CardContent>
    </Card>
  )
}
