/** Follows the system light or dark preference; the theme defines both palettes. */
export function followColorScheme(): void {
  const query = window.matchMedia("(prefers-color-scheme: dark)")
  const apply = () => document.documentElement.classList.toggle("dark", query.matches)
  apply()
  query.addEventListener("change", apply)
}
