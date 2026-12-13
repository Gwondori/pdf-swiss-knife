import i18n from "i18next";
import { initReactI18next } from "react-i18next";

import en from "./en";
import ko from "./ko";

export const SUPPORTED_LANGUAGES = ["ko", "en"] as const;
export type Language = (typeof SUPPORTED_LANGUAGES)[number];

const STORAGE_KEY = "pdf-swiss-knife.language";
const FALLBACK_LANGUAGE: Language = "en";

function isSupported(value: string | null): value is Language {
    return SUPPORTED_LANGUAGES.includes(value as Language);
}

// Stored choice first, then the OS/browser language, then English.
function initialLanguage(): Language {
    const stored = localStorage.getItem(STORAGE_KEY);
    if (isSupported(stored)) {
        return stored;
    }
    const system = navigator.language.split("-")[0];
    return isSupported(system) ? system : FALLBACK_LANGUAGE;
}

export function changeLanguage(language: Language) {
    localStorage.setItem(STORAGE_KEY, language);
    void i18n.changeLanguage(language);
}

void i18n.use(initReactI18next).init({
    resources: { en: { translation: en }, ko: { translation: ko } },
    lng: initialLanguage(),
    fallbackLng: FALLBACK_LANGUAGE,
    interpolation: { escapeValue: false },
});

export default i18n;
