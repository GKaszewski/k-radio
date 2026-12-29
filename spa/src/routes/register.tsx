import { useTranslation } from "react-i18next"
import { useState } from "react"
import { createFileRoute, Link } from "@tanstack/react-router"
import { Button } from "@/components/ui/button"
import { buttonLook } from "@/lib/button-style"
import { Card, CardContent } from "@/components/ui/card"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"
import {
  Empty,
  EmptyContent,
  EmptyDescription,
  EmptyHeader,
  EmptyTitle,
} from "@/components/ui/empty"
import { AuthCard } from "@/components/auth/auth-card"
import { FormError } from "@/components/auth/form-error"
import {
  PasswordStrength,
  isStrongEnough,
} from "@/components/auth/password-strength"
import { useRegister } from "@/hooks/use-auth"
import { useServerInfo } from "@/hooks/use-server"

export const Route = createFileRoute("/register")({ component: RegisterPage })

function RegisterPage() {
  const { t } = useTranslation()
  const [username, setUsername] = useState("")
  const [email, setEmail] = useState("")
  const [password, setPassword] = useState("")
  const register = useRegister()
  const { data: serverInfo } = useServerInfo()

  if (serverInfo && !serverInfo.isRegistrationOpen) {
    return <RegistrationClosed />
  }

  return (
    <AuthCard title={t("auth.createAccount")} subtitle={t("auth.thenConnect")}>
      <form
        onSubmit={(event) => {
          event.preventDefault()
          register.mutate({ username, email, password })
        }}
        className="flex flex-col gap-4"
      >
        <div className="flex flex-col gap-2">
          <Label htmlFor="username">{t("common.username")}</Label>
          <Input
            id="username"
            autoCapitalize="none"
            autoCorrect="off"
            spellCheck={false}
            value={username}
            onChange={(event) => setUsername(event.target.value)}
            autoComplete="username"
            required
          />
        </div>

        <div className="flex flex-col gap-2">
          <Label htmlFor="email">{t("common.email")}</Label>
          <Input
            id="email"
            type="email"
            value={email}
            onChange={(event) => setEmail(event.target.value)}
            autoComplete="email"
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
            autoComplete="new-password"
            aria-describedby="password-strength"
            required
          />
          <PasswordStrength password={password} />
        </div>

        <FormError error={register.error} />

        <Button
          type="submit"
          disabled={register.isPending || !isStrongEnough(password)}
          className="w-full"
        >
          {register.isPending ? t("auth.creating") : t("auth.createAccount")}
        </Button>

        <p className="text-center text-sm text-muted-foreground">
          {t("auth.haveAccount")}{" "}
          <Link
            to="/login"
            className="inline-block py-3 text-primary underline"
          >
            {t("auth.signIn")}
          </Link>
        </p>
      </form>
    </AuthCard>
  )
}

function RegistrationClosed() {
  const { t } = useTranslation()
  return (
    <main className="flex min-h-svh items-center justify-center p-4">
      <Card className="w-full max-w-sm">
        <CardContent>
          <Empty>
            <EmptyHeader>
              <EmptyTitle>{t("auth.closedTitle")}</EmptyTitle>
              <EmptyDescription>{t("auth.closedText")}</EmptyDescription>
            </EmptyHeader>
            <EmptyContent>
              <Link to="/login" className={buttonLook({ variant: "outline" })}>
                {t("auth.backToSignIn")}
              </Link>
            </EmptyContent>
          </Empty>
        </CardContent>
      </Card>
    </main>
  )
}
