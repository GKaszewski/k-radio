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
  const [currentPassword, setCurrentPassword] = useState("")
  const [newPassword, setNewPassword] = useState("")
  const { user } = useAuth()
  const logout = useLogout()
  const changePassword = useChangePassword()

  return (
    <Card>
      <CardHeader>
        <CardTitle>Account</CardTitle>
      </CardHeader>
      <CardContent className="flex flex-col gap-6">
        <div className="flex items-center justify-between gap-3">
          <p className="truncate text-sm">
            {user ? `Signed in as ${user.username}` : ""}
          </p>
          <Button
            variant="outline"
            disabled={logout.isPending}
            onClick={() => logout.mutate()}
          >
            Sign out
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
            <FieldLabel htmlFor="current-password">Current password</FieldLabel>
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
            <FieldLabel htmlFor="new-password">New password</FieldLabel>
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
            Change password
          </Button>
        </form>
      </CardContent>
    </Card>
  )
}
