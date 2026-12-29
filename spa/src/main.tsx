import ReactDOM from "react-dom/client"
import { RouterProvider } from "@tanstack/react-router"
import {
  MutationCache,
  QueryClient,
  QueryClientProvider,
} from "@tanstack/react-query"
import { getRouter } from "./router"
import { toast, Toaster } from "@/components/ui/toast"
import { TooltipProvider } from "@/components/ui/tooltip"
import i18n from "@/i18n"
import { messageFor } from "@/lib/api-message"
import "./styles.css"

const queryClient = new QueryClient({
  mutationCache: new MutationCache({
    onSuccess: (_data, _vars, _ctx, mutation) => {
      const message = mutation.meta?.success
      if (message) toast.add({ title: i18n.t(message), type: "success" })
    },
    onError: (error, _vars, _ctx, mutation) => {
      if (mutation.meta?.silent) return
      toast.add({ title: messageFor(error), type: "error" })
    },
  }),
})

const router = getRouter()

ReactDOM.createRoot(document.getElementById("root")!).render(
  <QueryClientProvider client={queryClient}>
    <Toaster>
      <TooltipProvider delay={400}>
        <RouterProvider router={router} />
      </TooltipProvider>
    </Toaster>
  </QueryClientProvider>
)
