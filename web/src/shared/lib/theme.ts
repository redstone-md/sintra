import { useSyncExternalStore } from "react"

export const THEMES = ["light", "dark", "system"] as const
export type ThemeChoice = (typeof THEMES)[number]

const STORAGE_KEY = "sintra.theme"
const query = window.matchMedia("(prefers-color-scheme: dark)")
const listeners = new Set<() => void>()

function stored(): ThemeChoice {
  const value = localStorage.getItem(STORAGE_KEY)
  return (THEMES as readonly string[]).includes(value ?? "") ? (value as ThemeChoice) : "system"
}

let choice: ThemeChoice = stored()

function resolved(): "light" | "dark" {
  return choice === "system" ? (query.matches ? "dark" : "light") : choice
}

function apply(): void {
  document.documentElement.classList.toggle("dark", resolved() === "dark")
  listeners.forEach((listener) => listener())
}

/** Applies the saved choice and follows the system while the choice is "system". */
export function initTheme(): void {
  apply()
  query.addEventListener("change", apply)
}

export function setTheme(next: ThemeChoice): void {
  choice = next
  localStorage.setItem(STORAGE_KEY, next)
  apply()
}

function subscribe(listener: () => void): () => void {
  listeners.add(listener)
  return () => listeners.delete(listener)
}

/** The chosen theme and the one in effect, re-rendering on either change. */
export function useTheme(): { theme: ThemeChoice; resolvedTheme: "light" | "dark"; setTheme: typeof setTheme } {
  const theme = useSyncExternalStore(subscribe, () => choice)
  const resolvedTheme = useSyncExternalStore(subscribe, resolved)
  return { theme, resolvedTheme, setTheme }
}
