import type { ReactNode } from "react"
import { Link } from "@tanstack/react-router"
import { Radio, Settings } from "lucide-react"
import { PlayerBar } from "@/components/player/player-bar"
import { PlayerProvider } from "@/components/player/player-provider"
import { buttonLook } from "@/lib/button-style"

export function AppShell({ children }: { children: ReactNode }) {
  return (
    <PlayerProvider>
      <div className="mx-auto min-h-svh max-w-6xl px-4 pb-32 app-column lg:px-8">
        <header className="flex items-center justify-between py-5">
          <Link to="/" className="flex items-center gap-2 text-xl font-bold">
            <Radio className="text-primary" aria-hidden="true" />
            K-Radio
          </Link>
          <Link
            to="/settings"
            aria-label="Settings"
            className={buttonLook({ variant: "ghost", size: "icon-lg" })}
          >
            <Settings aria-hidden="true" />
          </Link>
        </header>
        <main>{children}</main>
      </div>
      <PlayerBar />
    </PlayerProvider>
  )
}
