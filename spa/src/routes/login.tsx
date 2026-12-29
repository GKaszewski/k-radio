import { useTranslation } from "react-i18next"
import { useState } from "react"
import { createFileRoute, Link } from "@tanstack/react-router"
import { Button } from "@/components/ui/button"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"
import { AuthCard } from "@/components/auth/auth-card"
import { FormError } from "@/components/auth/form-error"
import { useLogin } from "@/hooks/use-auth"
import { useServerInfo } from "@/hooks/use-server"

export const Route = createFileRoute("/login")({ component: LoginPage })

function LoginPage() {
  const { t } = useTranslation()
  const [identifier, setIdentifier] = useState("")
  const [password, setPassword] = useState("")
  const login = useLogin()
  const { data: serverInfo } = useServerInfo()

  return (
    <AuthCard title="K-Radio" subtitle={t("auth.tagline")}>
      <form
        onSubmit={(event) => {
          event.preventDefault()
          login.mutate({ identifier, password })
        }}
        className="flex flex-col gap-4"
      >
        <div className="flex flex-col gap-2">
          <Label htmlFor="identifier">{t("auth.identifier")}</Label>
          <Input
            id="identifier"
            autoCapitalize="none"
            autoCorrect="off"
            spellCheck={false}
            value={identifier}
            onChange={(event) => setIdentifier(event.target.value)}
            autoComplete="username"
            required
          />
        </div>

        <div className="flex flex-col gap-2">
          <Label htmlFor="password">{t("common.password")}</Label>
          <Input
            id="password"
            type="password"
            value={password}
            onChange={(event) => setPassword(event.target.value)}
            autoComplete="current-password"
            required
          />
        </div>

        <FormError error={login.error} />

        <Button type="submit" disabled={login.isPending} className="w-full">
          {login.isPending ? t("auth.signingIn") : t("auth.signIn")}
        </Button>

        {serverInfo?.isRegistrationOpen && (
          <p className="text-center text-sm text-muted-foreground">
            {t("auth.noAccount")}{" "}
            <Link
              to="/register"
              className="inline-block py-3 text-primary underline"
            >
              {t("auth.register")}
            </Link>
          </p>
        )}
      </form>
    </AuthCard>
  )
}
