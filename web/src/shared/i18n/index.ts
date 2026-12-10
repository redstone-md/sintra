import i18n from "i18next"
import { initReactI18next } from "react-i18next"
import enChatgpt from "@/shared/i18n/chatgpt.en.json"
import ruChatgpt from "@/shared/i18n/chatgpt.ru.json"
import enConnections from "@/shared/i18n/connections.en.json"
import en from "@/shared/i18n/en.json"
import enExtensions from "@/shared/i18n/extensions.en.json"
import ruExtensions from "@/shared/i18n/extensions.ru.json"
import ruConnections from "@/shared/i18n/connections.ru.json"
import ru from "@/shared/i18n/ru.json"

const STORAGE_KEY = "sintra.lang"

type Strings = typeof en
type Connections = typeof enConnections
type Chatgpt = typeof enChatgpt
type Extensions = typeof enExtensions

// Keys, bot tokens, channels, the ChatGPT sign-in, MCP servers and skills live in
// their own files per language to keep each file short.
function withConnections(base: Strings, connections: Connections, chatgpt: Chatgpt, extensions: Extensions) {
  return {
    ...base,
    ...connections,
    ...chatgpt,
    ...extensions,
    nav: { ...base.nav, ...extensions.nav },
    settings: { ...base.settings, ...connections.settings },
  }
}

function initialLanguage(): "ru" | "en" {
  const saved = localStorage.getItem(STORAGE_KEY)
  if (saved === "ru" || saved === "en") return saved
  return navigator.language.toLowerCase().startsWith("ru") ? "ru" : "en"
}

void i18n.use(initReactI18next).init({
  resources: {
    en: { translation: withConnections(en, enConnections, enChatgpt, enExtensions) },
    ru: { translation: withConnections(ru, ruConnections, ruChatgpt, ruExtensions) },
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
