import { StrictMode } from "react"
import { createRoot } from "react-dom/client"

import "@/index.css"
import "@/shared/i18n"
import { App } from "@/app/app"
import { TooltipProvider } from "@/components/ui/tooltip"
import { SessionProvider } from "@/features/auth/session"
import { followColorScheme } from "@/shared/lib/color-scheme"

followColorScheme()

const root = document.getElementById("root")
if (!root) throw new Error("#root is missing from index.html")

createRoot(root).render(
  <StrictMode>
    <SessionProvider>
      <TooltipProvider>
        <App />
      </TooltipProvider>
    </SessionProvider>
  </StrictMode>,
)
