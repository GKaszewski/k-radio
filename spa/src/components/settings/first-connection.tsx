import { ConnectLibraryForm } from "./connect-library-form"
import {
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
} from "@/components/ui/card"

export function FirstConnection() {
  return (
    <Card className="mx-auto w-full max-w-xl">
      <CardHeader>
        <CardTitle>Connect your music</CardTitle>
        <CardDescription>
          K-Radio plays from Navidrome or any other Subsonic server. Your files
          are only read, never changed.
        </CardDescription>
      </CardHeader>
      <CardContent>
        <ConnectLibraryForm />
      </CardContent>
    </Card>
  )
}
