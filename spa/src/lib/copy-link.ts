import { toast } from "@/components/ui/toast"
import i18n from "@/i18n"

export async function copyLink(url: string | null, message: string) {
  if (!url) return
  try {
    await navigator.clipboard.writeText(url)
    toast.add({ title: message, type: "success" })
  } catch {
    toast.add({
      title: i18n.t("menu.copyByHand"),
      description: url,
      timeout: 0,
    })
  }
}
