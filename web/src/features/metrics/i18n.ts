import i18n from "@/shared/i18n"
import en from "@/features/metrics/i18n/en.json"
import ru from "@/features/metrics/i18n/ru.json"

// Merged into the shared namespace so the sidebar and the command menu find `nav.monitoring`.
i18n.addResourceBundle("en", "translation", en, true, false)
i18n.addResourceBundle("ru", "translation", ru, true, false)
