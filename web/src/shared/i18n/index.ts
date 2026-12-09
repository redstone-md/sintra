import i18n from "i18next"
import { initReactI18next } from "react-i18next"
import enConnections from "@/shared/i18n/connections.en.json"
import en from "@/shared/i18n/en.json"
import ruConnections from "@/shared/i18n/connections.ru.json"
import ru from "@/shared/i18n/ru.json"

const STORAGE_KEY = "sintra.lang"

type Strings = typeof en
type Connections = typeof enConnections

// Keys, bot tokens and channels live in their own file per language to keep each file short.
function withConnections(base: Strings, connections: Connections) {
  return { ...base, ...connections, settings: { ...base.settings, ...connections.settings } }
}

function initialLanguage(): "ru" | "en" {
  const saved = localStorage.getItem(STORAGE_KEY)
  if (saved === "ru" || saved === "en") return saved
  return navigator.language.toLowerCase().startsWith("ru") ? "ru" : "en"
}

void i18n.use(initReactI18next).init({
  resources: {
    en: { translation: withConnections(en, enConnections) },
    ru: { translation: withConnections(ru, ruConnections) },
  },
  lng: initialLanguage(),
  fallbackLng: "en",
  interpolation: { escapeValue: false },
})

i18n.on("languageChanged", (lang) => {
  localStorage.setItem(STORAGE_KEY, lang)
  document.documentElement.lang = lang
})
document.documentElement.lang = i18n.language

export function toggleLanguage(): void {
  void i18n.changeLanguage(i18n.language === "ru" ? "en" : "ru")
}

export default i18n
