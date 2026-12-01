//! The launcher's languages and their translations. `Lang` is a Settings field (persisted in
//! `settings.json`); `Lang::tr` maps a stable key to the string in the chosen language, falling
//! back to the key itself (the English) when a key isn't listed yet, so untranslated strings keep
//! working.

use serde::{Deserialize, Serialize};

/// The languages the launcher speaks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Lang {
    #[default]
    English,
    Chinese,
    Russian,
}

impl Lang {
    /// Every language, for the Settings picker.
    pub const ALL: [Lang; 3] = [Lang::English, Lang::Chinese, Lang::Russian];

    /// The language's own name, for the picker.
    pub fn label(self) -> &'static str {
        match self {
            Lang::English => "English",
            Lang::Chinese => "中文",
            Lang::Russian => "Русский",
        }
    }

    /// The translation of `key`, or `key` when it isn't listed (English stays as the key).
    pub fn tr<'a>(self, key: &'a str) -> &'a str {
        for (k, en, zh, ru) in STRINGS {
            if *k == key {
                return match self {
                    Lang::English => en,
                    Lang::Chinese => zh,
                    Lang::Russian => ru,
                };
            }
        }
        key
    }
}

/// `(key, English, Chinese, Russian)`. Add a row to translate another string.
const STRINGS: &[(&str, &str, &str, &str)] = &[
    // Navigation.
    ("nav.home", "Home", "主页", "Главная"),
    ("nav.mods", "Mods", "模组", "Моды"),
    ("nav.servers", "Servers", "服务器", "Серверы"),
    ("nav.versions", "Versions", "版本", "Версии"),
    ("nav.notes", "Patch notes", "更新日志", "Журнал изменений"),
    ("nav.settings", "Settings", "设置", "Настройки"),
    // Settings page.
    (
        "settings.subtitle",
        "Accounts, updates, and the launcher itself.",
        "账户、更新和启动器本身。",
        "Аккаунты, обновления и сам лаунчер.",
    ),
    ("group.account", "Account", "账户", "Аккаунт"),
    ("group.updates", "Updates", "更新", "Обновления"),
    ("group.launcher", "Launcher", "启动器", "Лаунчер"),
    ("group.game", "Game", "游戏", "Игра"),
    ("group.mod-browser", "Mod browser", "模组浏览器", "Браузер модов"),
    ("group.ai", "AI", "AI", "ИИ"),
    ("group.about", "About", "关于", "О программе"),
    ("language", "Language", "语言", "Язык"),
    (
        "install-new-versions",
        "Install new versions automatically",
        "自动安装新版本",
        "Устанавливать новые версии автоматически",
    ),
    (
        "install-new-versions.desc",
        "Your selected version only changes if you were playing the newest one.",
        "只有当你玩的是最新版本时，所选版本才会切换。",
        "Выбранная версия меняется, только если вы играли в последнюю.",
    ),
    ("appearance", "Appearance", "外观", "Внешний вид"),
    (
        "appearance.desc",
        "Dark by default. System follows your computer's light or dark.",
        "默认深色。跟随系统则随电脑的浅色/深色切换。",
        "По умолчанию тёмная. Системная — следует за темой компьютера.",
    ),
    ("show-opening", "Show the opening", "显示开场动画", "Показывать заставку"),
    (
        "show-opening.desc",
        "The wordmark, while the release list loads.",
        "加载发行列表时显示字标。",
        "Логотип, пока загружается список версий.",
    ),
    ("game-arguments", "Game arguments", "游戏参数", "Аргументы игры"),
    (
        "game-arguments.desc",
        "Extra arguments for the game, passed through as-is (quotes group a word with spaces). Applies the next time the game starts.",
        "游戏的额外参数，原样传入（引号把带空格的词括成一组）。下次启动游戏时生效。",
        "Дополнительные аргументы для игры, передаются как есть (кавычки объединяют слово с пробелами). Применяются при следующем запуске.",
    ),
    ("curseforge-key", "CurseForge API key", "CurseForge API 密钥", "API-ключ CurseForge"),
    (
        "curseforge-key.desc",
        "With a key, CurseForge is a source on the Mods page. Modrinth stays the default; leave this empty for Modrinth only.",
        "填入密钥后，Mods 页会提供 CurseForge 源。Modrinth 仍是默认；留空则仅 Modrinth。",
        "С ключом CurseForge становится источником на странице модов. Modrinth остаётся по умолчанию; оставьте пустым, чтобы использовать только Modrinth.",
    ),
    ("data-folder", "Data folder", "数据文件夹", "Папка данных"),
    ("logs", "Logs", "日志", "Журналы"),
    ("applications-menu", "Applications menu", "应用程序菜单", "Меню приложений"),
    // Common actions.
    ("play", "Play", "开始游戏", "Играть"),
    ("running", "Running", "运行中", "Запущено"),
    ("install", "Install", "安装", "Установить"),
    ("remove", "Remove", "移除", "Удалить"),
    ("update", "Update", "更新", "Обновить"),
    ("check-now", "Check now", "立即检查", "Проверить сейчас"),
    ("restart", "Restart", "重启", "Перезапустить"),
    ("open", "Open", "打开", "Открыть"),
];
