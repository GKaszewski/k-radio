import "@tanstack/react-query"
import type en from "./locales/en.json"

declare module "@tanstack/react-query" {
  interface Register {
    mutationMeta: {
      success?: `toast.${keyof typeof en.toast}`
      silent?: boolean
    }
  }
}
