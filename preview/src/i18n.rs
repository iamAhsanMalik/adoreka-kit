//! Documentation hub localization (`en` LTR, `ur` RTL, `es` LTR) powered by `dx-docs-kit`.

use dx_docs_kit::prelude::*;

/// Supported documentation locales shown in the built-in `dx-docs-kit` language switcher.
pub const LOCALES: &[LocaleOption] = &[
    LocaleOption {
        code: "en",
        label: "English",
        native_label: "English",
        rtl: false,
    },
    LocaleOption {
        code: "ur",
        label: "Urdu",
        native_label: "اردو",
        rtl: true,
    },
    LocaleOption {
        code: "es",
        label: "Spanish",
        native_label: "Español",
        rtl: false,
    },
];

/// Localized shell chrome labels for the active documentation locale.
pub fn shell_labels_for(locale: &str) -> ShellLabels {
    match locale {
        "ur" => ShellLabels {
            search_trigger: "تلاش کریں…",
            sidebar_filter: "صفحات فلٹر کریں…",
            palette_placeholder: "دستاویزات تلاش کریں…",
            palette_empty: "کوئی نتیجہ نہیں ملا",
            on_this_page: "اس صفحے پر",
            quick_install: "فوری انسٹال",
            library_snapshot: "لائبریری خلاصہ",
            ai_resources: "AI وسائل",
            previous: "پچھلا",
            next: "اگلا",
            mobile_overview: "جائزہ",
            mobile_browse: "تلاش",
            mobile_search: "ڈھونڈیں",
            mobile_theme: "تھیم",
            ..ShellLabels::default()
        },
        "es" => ShellLabels {
            search_trigger: "Buscar…",
            sidebar_filter: "Filtrar páginas…",
            palette_placeholder: "Buscar en la documentación…",
            palette_empty: "Sin resultados",
            on_this_page: "En esta página",
            quick_install: "Instalación rápida",
            library_snapshot: "Resumen",
            ai_resources: "Recursos de IA",
            previous: "Anterior",
            next: "Siguiente",
            mobile_overview: "Resumen",
            mobile_browse: "Explorar",
            mobile_search: "Buscar",
            mobile_theme: "Tema",
            ..ShellLabels::default()
        },
        _ => ShellLabels::default(),
    }
}
