import { useTranslation } from "react-i18next"
import { cn } from "@/lib/utils"

const SHORTEST_SENSIBLE = 10

interface Requirement {
  describes: "password.length" | "password.mix"
  met: (password: string) => boolean
}

const REQUIREMENTS: Requirement[] = [
  {
    describes: "password.length",
    met: (password) => password.length >= SHORTEST_SENSIBLE,
  },
  {
    describes: "password.mix",
    met: (password) =>
      (/\p{L}/u.test(password) && /\d/.test(password)) || password.length >= 20,
  },
]

export function isStrongEnough(password: string): boolean {
  return REQUIREMENTS.every((requirement) => requirement.met(password))
}

export function PasswordStrength({ password }: { password: string }) {
  const { t } = useTranslation()
  if (!password) {
    return (
      <p id="password-strength" className="text-xs text-muted-foreground">
        {t("password.hint", { count: SHORTEST_SENSIBLE })}
      </p>
    )
  }

  return (
    <ul id="password-strength" className="flex list-none flex-col gap-0.5 p-0">
      {REQUIREMENTS.map((requirement) => {
        const met = requirement.met(password)

        return (
          <li
            key={requirement.describes}
            className={cn(
              "text-xs",
              met ? "text-muted-foreground" : "text-destructive"
            )}
          >
            <span aria-hidden="true">{met ? "✓" : "•"}</span>{" "}
            {t(requirement.describes, { count: SHORTEST_SENSIBLE })}
            <span className="sr-only">{` (${met ? t("password.met") : t("password.notMet")})`}</span>
          </li>
        )
      })}
    </ul>
  )
}
