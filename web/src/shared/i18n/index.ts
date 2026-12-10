import i18n from "i18next"
import { initReactI18next } from "react-i18next"
import enChatgpt from "@/shared/i18n/chatgpt.en.json"
import ruChatgpt from "@/shared/i18n/chatgpt.ru.json"
import enConnections from "@/shared/i18n/connections.en.json"
import en from "@/shared/i18n/en.json"
import ruConnections from "@/shared/i18n/connections.ru.json"
import ru from "@/shared/i18n/ru.json"
import enSchedule from "@/shared/i18n/schedule.en.json"
import ruSchedule from "@/shared/i18n/schedule.ru.json"

const STORAGE_KEY = "sintra.lang"

type Strings = typeof en
type Connections = typeof enConnections
type Chatgpt = typeof enChatgpt
type Schedule = typeof enSchedule

// Keys, bot tokens, channels, the ChatGPT sign-in and the schedule live in their
// own files per language to keep each file short.
function withConnections(base: Strings, connections: Connections, chatgpt: Chatgpt, schedule: Schedule) {
  return {
    ...base,
    ...connections,
    ...chatgpt,
    ...schedule,
    settings: { ...base.settings, ...connections.settings, ...schedule.settings },
  }
}

function initialLanguage(): "ru" | "en" {
  const saved = localStorage.getItem(STORAGE_KEY)
  if (saved === "ru" || saved === "en") return saved
  return navigator.language.toLowerCase().startsWith("ru") ? "ru" : "en"
}

void i18n.use(initReactI18next).init({
  resources: {
    en: { translation: withConnections(en, enConnections, enChatgpt, enSchedule) },
    ru: { translation: withConnections(ru, ruConnections, ruChatgpt, ruSchedule) },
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
