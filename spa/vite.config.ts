import { defineConfig } from "vite"
import { TanStackRouterVite } from "@tanstack/router-plugin/vite"
import viteReact from "@vitejs/plugin-react"
import tailwindcss from "@tailwindcss/vite"

const BACKEND = "http://localhost:3000"

const VENDOR_GROUPS = [
  { name: "react", test: /node_modules[/\\](react|react-dom|scheduler)[/\\]/ },
  { name: "base-ui", test: /node_modules[/\\]@base-ui[/\\]/ },
  { name: "tanstack", test: /node_modules[/\\]@tanstack[/\\]/ },
]

const config = defineConfig({
  resolve: { tsconfigPaths: true },
  plugins: [tailwindcss(), TanStackRouterVite(), viteReact()],
  server: {
    proxy: {
      "/api": BACKEND,
      "/listen": BACKEND,
    },
  },
  build: {
    rolldownOptions: {
      output: {
        advancedChunks: {
          minSize: 12_000,
          groups: VENDOR_GROUPS.map((group, index) => ({
            ...group,
            priority: VENDOR_GROUPS.length - index,
          })),
        },
      },
    },
  },
})

export default config
