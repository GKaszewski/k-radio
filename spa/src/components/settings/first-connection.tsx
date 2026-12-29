import { useTranslation } from "react-i18next"
import { ConnectLibraryForm } from "./connect-library-form"
import {
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
} from "@/components/ui/card"

export function FirstConnection() {
  const { t } = useTranslation()
  return (
    <Card className="mx-auto w-full max-w-xl">
      <CardHeader>
        <CardTitle>{t("library.connectTitle")}</CardTitle>
        <CardDescription>{t("library.connectText")}</CardDescription>
      </CardHeader>
      <CardContent>
        <ConnectLibraryForm />
      </CardContent>
    </Card>
  )
}
