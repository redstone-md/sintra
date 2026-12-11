import { StrictMode } from "react"
import { createRoot } from "react-dom/client"

import "@/index.css"
import "@/shared/i18n"
import { App } from "@/app/app"
import { Toaster } from "@/components/ui/sonner"
import { TooltipProvider } from "@/components/ui/tooltip"
import { SessionProvider } from "@/features/auth/session"
import { initTheme } from "@/shared/lib/theme"
import { MotionProvider } from "@/shared/ui/motion"

initTheme()

const root = document.getElementById("root")
if (!root) throw new Error("#root is missing from index.html")

createRoot(root).render(
  <StrictMode>
    <SessionProvider>
      <MotionProvider>
        <TooltipProvider>
          <App />
          <Toaster position="bottom-right" closeButton />
        </TooltipProvider>
      </MotionProvider>
    </SessionProvider>
  </StrictMode>,
)
