import { ApiError } from "@/api/client"
import i18n from "@/i18n"
import { SERVER_MESSAGES } from "@/lib/server-messages"

export function messageFor(error: unknown): string {
  if (!(error instanceof ApiError)) return i18n.t("errors.unreachable")
  if (error.status === 429) return i18n.t("errors.tooManyRequests")

  const { message } = error
  const known = SERVER_MESSAGES.find(([start]) => message.startsWith(start))
  return known
    ? i18n.t(`errors.${known[1]}`)
    : i18n.t("errors.other", { message })
}
