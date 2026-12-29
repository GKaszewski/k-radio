import { createFileRoute } from "@tanstack/react-router"
import { AccountCard } from "@/components/settings/account-card"
import { LibraryCard } from "@/components/settings/library-card"
import { useLibrary } from "@/hooks/use-library"

export const Route = createFileRoute("/_auth/settings")({
  component: SettingsPage,
})

function SettingsPage() {
  const { data: library } = useLibrary()

  return (
    <div className="mx-auto flex max-w-xl flex-col gap-5">
      <h1 className="text-2xl font-bold">Settings</h1>
      {library && <LibraryCard library={library} />}
      <AccountCard />
    </div>
  )
}
