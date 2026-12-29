import { Hint } from "@/components/ui/hint"
import { useTranslation } from "react-i18next"
import type { ReactNode } from "react"
import { Link } from "@tanstack/react-router"
import { Settings } from "lucide-react"
import { PlayerBar } from "@/components/player/player-bar"
import { PlayerProvider } from "@/components/player/player-provider"
import { buttonLook } from "@/lib/button-style"

export function AppShell({ children }: { children: ReactNode }) {
  const { t } = useTranslation()
  return (
    <PlayerProvider>
      <div className="mx-auto min-h-svh max-w-6xl pt-safe px-safe pb-player app-column">
        <header className="flex items-center justify-between py-5">
          <Link to="/" className="flex items-center gap-2 text-xl font-bold">
            <img src="/logo192.png" alt="" className="size-10" />
            K-Radio
          </Link>
          <Hint text={t("common.settings")}>
            <Link
              to="/settings"
              aria-label={t("common.settings")}
              className={buttonLook({ variant: "ghost", size: "icon-lg" })}
            >
              <Settings aria-hidden="true" />
            </Link>
          </Hint>
        </header>
        <main>{children}</main>
      </div>
      <PlayerBar />
    </PlayerProvider>
  )
}
