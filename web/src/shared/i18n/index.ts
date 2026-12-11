import i18n from "i18next"
import { initReactI18next } from "react-i18next"
import enBrowser from "@/shared/i18n/browser.en.json"
import ruBrowser from "@/shared/i18n/browser.ru.json"
import enChat from "@/shared/i18n/chat.en.json"
import ruChat from "@/shared/i18n/chat.ru.json"
import enDash from "@/shared/i18n/dashboard.en.json"
import ruDash from "@/shared/i18n/dashboard.ru.json"
import enChatgpt from "@/shared/i18n/chatgpt.en.json"
import ruChatgpt from "@/shared/i18n/chatgpt.ru.json"
import enConnections from "@/shared/i18n/connections.en.json"
import en from "@/shared/i18n/en.json"
import enExtensions from "@/shared/i18n/extensions.en.json"
import enMemory from "@/shared/i18n/memory.en.json"
import ruMemory from "@/shared/i18n/memory.ru.json"
import ruExtensions from "@/shared/i18n/extensions.ru.json"
import ruConnections from "@/shared/i18n/connections.ru.json"
import ru from "@/shared/i18n/ru.json"
import enSchedule from "@/shared/i18n/schedule.en.json"
import ruSchedule from "@/shared/i18n/schedule.ru.json"
import enShell from "@/shared/i18n/shell.en.json"
import enSoundpad from "@/shared/i18n/soundpad.en.json"
import ruSoundpad from "@/shared/i18n/soundpad.ru.json"
import enRecordings from "@/shared/i18n/recordings.en.json"
import ruRecordings from "@/shared/i18n/recordings.ru.json"
import ruShell from "@/shared/i18n/shell.ru.json"
import enTools from "@/shared/i18n/tools.en.json"
import ruTools from "@/shared/i18n/tools.ru.json"
import enRecognition from "@/shared/i18n/recognition.en.json"
import ruRecognition from "@/shared/i18n/recognition.ru.json"
import enLayout from "@/shared/i18n/layout.en.json"
import ruLayout from "@/shared/i18n/layout.ru.json"
import enUsers from "@/shared/i18n/users.en.json"
import ruUsers from "@/shared/i18n/users.ru.json"
import enVoices from "@/shared/i18n/voices.en.json"
import ruVoices from "@/shared/i18n/voices.ru.json"

const STORAGE_KEY = "sintra.lang"

type Strings = typeof en
type Connections = typeof enConnections
type Chatgpt = typeof enChatgpt
type Tools = typeof enTools
type VoiceStrings = typeof enVoices
type RecognitionStrings = typeof enRecognition
type Schedule = typeof enSchedule
type Extensions = typeof enExtensions
type MemoryStrings = typeof enMemory
type Shell = typeof enShell
type SoundpadStrings = typeof enSoundpad
type RecordingStrings = typeof enRecordings
type BrowserStrings = typeof enBrowser
type LayoutStrings = typeof enLayout

// Keys, bot tokens, channels, the ChatGPT sign-in, the tools settings, the voices,
// speech recognition, the schedule, memory, MCP servers, skills, the soundpad, recordings, the browser, the page layouts and the app shell live in their own files
// per language to keep each file short.
function withConnections(
  base: Strings,
  connections: Connections,
  chatgpt: Chatgpt,
  tools: Tools,
  voices: VoiceStrings,
  recognition: RecognitionStrings,
  schedule: Schedule,
  extensions: Extensions,
  memory: MemoryStrings,
  shell: Shell,
  soundpad: SoundpadStrings,
  recordings: RecordingStrings,
  browser: BrowserStrings,
  layout: LayoutStrings,
) {
  return {
    ...base,
    ...shell,
    ...connections,
    ...chatgpt,
    ...schedule,
    ...extensions,
    memory: memory.memory,
    soundpad: soundpad.soundpad,
    recordings: recordings.recordings,
    browser: browser.browser,
    layout: layout.layout,
    nav: { ...base.nav, ...extensions.nav, ...memory.nav, ...soundpad.nav, ...recordings.nav, ...browser.nav },
    intent: { ...base.intent, ...voices.intent },
    settings: {
      ...base.settings,
      ...connections.settings,
      ...tools.settings,
      ...voices.settings,
      recognition: recognition.settings.recognition,
      ...schedule.settings,
      persona: memory.settings.persona,
      memory: memory.settings.memory,
      context: memory.settings.context,
    },
  }
}

// Users and the chat have their own files; merged on top so the shared function above stays as it is.
function withUsers<T extends { nav: object }>(base: T, users: typeof enUsers, chat: typeof enChat, dash: typeof enDash) {
  return { ...base, dash: dash.dash, chat: chat.chat, users: users.users, confirm: users.confirm, nav: { ...base.nav, ...users.nav, ...dash.nav } }
}

function initialLanguage(): "ru" | "en" {
  const saved = localStorage.getItem(STORAGE_KEY)
  if (saved === "ru" || saved === "en") return saved
  return navigator.language.toLowerCase().startsWith("ru") ? "ru" : "en"
}

void i18n.use(initReactI18next).init({
  resources: {
    en: {
      translation: withUsers(withConnections(
        en,
        enConnections,
        enChatgpt,
        enTools,
        enVoices,
        enRecognition,
        enSchedule,
        enExtensions,
        enMemory,
        enShell,
        enSoundpad,
        enRecordings,
        enBrowser,
        enLayout,
      ), enUsers, enChat, enDash),
    },
    ru: {
      translation: withUsers(withConnections(
        ru,
        ruConnections,
        ruChatgpt,
        ruTools,
        ruVoices,
        ruRecognition,
        ruSchedule,
        ruExtensions,
        ruMemory,
        ruShell,
        ruSoundpad,
        ruRecordings,
        ruBrowser,
        ruLayout,
      ), ruUsers, ruChat, ruDash),
    },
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

export const LANGUAGES = ["ru", "en"] as const
export type Language = (typeof LANGUAGES)[number]

export function setLanguage(lang: Language): void {
  void i18n.changeLanguage(lang)
}

export function toggleLanguage(): void {
  setLanguage(i18n.language === "ru" ? "en" : "ru")
}

export default i18n
