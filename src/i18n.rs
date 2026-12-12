//! Tiny localization layer: `t(lang, "english", "русский")`.
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    En,
    Ru,
}

impl Default for Lang {
    fn default() -> Self {
        Lang::En
    }
}

impl Lang {
    pub fn is_ru(self) -> bool {
        self == Lang::Ru
    }
}

pub fn t(l: Lang, en: &'static str, ru: &'static str) -> &'static str {
    if l.is_ru() { ru } else { en }
}

/// Category names come from JSON in English; this translates them for display.
pub fn cat(l: Lang, c: &str) -> String {
    if !l.is_ru() {
        return c.to_string();
    }
    let r = match c {
        "All" => "Все",
        "Browsers" => "Браузеры",
        "Communication" => "Общение",
        "Games" => "Игры",
        "Development" => "Разработка",
        "Utilities" => "Утилиты",
        "Hardware" => "Железо",
        "Media" => "Медиа",
        "Office" => "Офис",
        "Security" => "Безопасность",
        "Runtimes" => "Библиотеки",
        "Found" => "Найдено в поиске",
        "Privacy" => "Приватность",
        "Accessibility" => "Спец. возможности",
        "Input" => "Ввод",
        "Explorer" => "Проводник",
        "Taskbar" => "Панель задач",
        "Appearance" => "Оформление",
        "Gaming" => "Игры",
        "Performance" => "Производительность",
        "Network" => "Сеть",
        "System" => "Система",
        "Debloat" => "Очистка",
        "Microsoft Apps" => "Приложения Microsoft",
        "Ecosystem" => "Экосистема",
        "Web Services" => "Веб-сервисы",
        "Developer" => "Для разработчиков",
        other => return other.to_string(),
    };
    r.to_string()
}
