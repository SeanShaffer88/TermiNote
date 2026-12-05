//! Theme registry shared by the settings picker and the first-launch prompt.

use std::collections::BTreeMap;

use wasm_bindgen::JsCast;

pub const DEFAULT_THEME: &str = "terminal-green";

/// Every CSS custom property a theme (built-in or custom) may override.
pub const THEME_VARS: [&str; 16] = [
    "--bg",
    "--surface",
    "--surface-alt",
    "--border",
    "--card-border",
    "--accent",
    "--accent-soft",
    "--bright",
    "--dim",
    "--muted",
    "--tag",
    "--text",
    "--on-accent",
    "--panel-grad-a",
    "--panel-grad-b",
    "--scanline",
];

pub struct ThemeDef {
    pub id: &'static str,
    pub label: &'static str,
    pub swatch: [&'static str; 3],
}

pub const THEMES: &[ThemeDef] = &[
    ThemeDef {
        id: "terminal-green",
        label: "Terminal Green",
        swatch: ["#0a0d0b", "#01a25e", "#c9ecd4"],
    },
    ThemeDef {
        id: "minimalist",
        label: "Minimalist",
        swatch: ["#181818", "#0078d4", "#cccccc"],
    },
    ThemeDef {
        id: "catppuccin",
        label: "Catppuccin Mocha",
        swatch: ["#1e1e2e", "#89b4fa", "#cdd6f4"],
    },
    ThemeDef {
        id: "nord",
        label: "Nord",
        swatch: ["#2e3440", "#88c0d0", "#d8dee9"],
    },
    ThemeDef {
        id: "tokyo-night",
        label: "Tokyo Night",
        swatch: ["#1a1b26", "#7aa2f7", "#a9b1d6"],
    },
    ThemeDef {
        id: "dracula",
        label: "Dracula",
        swatch: ["#282a36", "#bd93f9", "#f8f8f2"],
    },
    ThemeDef {
        id: "gruvbox-dark",
        label: "Gruvbox Dark",
        swatch: ["#282828", "#fabd2f", "#ebdbb2"],
    },
    ThemeDef {
        id: "everforest",
        label: "Everforest",
        swatch: ["#2d353b", "#a7c080", "#d3c6aa"],
    },
    ThemeDef {
        id: "rose-pine",
        label: "Rosé Pine",
        swatch: ["#191724", "#ebbcba", "#e0def4"],
    },
    ThemeDef {
        id: "kanagawa",
        label: "Kanagawa",
        swatch: ["#1f1f28", "#7e9cd8", "#dcd7ba"],
    },
    ThemeDef {
        id: "monokai",
        label: "Monokai",
        swatch: ["#272822", "#a6e22e", "#f8f8f2"],
    },
    ThemeDef {
        id: "solarized-dark",
        label: "Solarized Dark",
        swatch: ["#002b36", "#268bd2", "#93a1a1"],
    },
    ThemeDef {
        id: "solarized-light",
        label: "Solarized Light",
        swatch: ["#fdf6e3", "#268bd2", "#657b83"],
    },
    ThemeDef {
        id: "oled-black",
        label: "OLED Black",
        swatch: ["#000000", "#30d158", "#e0e0e0"],
    },
];

pub fn resolve_theme(id: &str) -> &'static str {
    THEMES
        .iter()
        .find(|theme| theme.id == id)
        .map(|theme| theme.id)
        .unwrap_or(DEFAULT_THEME)
}

pub fn set_document_theme(theme: &str) {
    if let Some(element) = document_element() {
        let _ = element.set_attribute("data-theme", theme);
    }
}

fn document_element() -> Option<web_sys::Element> {
    web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.document_element())
}

pub fn clear_custom_vars() {
    if let Some(element) = document_element() {
        let Some(html) = element.dyn_ref::<web_sys::HtmlElement>() else {
            return;
        };
        let style = html.style();
        for name in THEME_VARS {
            let _ = style.remove_property(name);
        }
    }
}

pub fn apply_custom_vars(vars: &BTreeMap<String, String>) {
    if let Some(element) = document_element() {
        let Some(html) = element.dyn_ref::<web_sys::HtmlElement>() else {
            return;
        };
        let style = html.style();
        for name in THEME_VARS {
            match vars.get(name) {
                Some(value) => {
                    let _ = style.set_property(name, value);
                }
                None => {
                    let _ = style.remove_property(name);
                }
            }
        }
    }
}

pub fn remove_document_theme() {
    if let Some(element) = document_element() {
        let _ = element.remove_attribute("data-theme");
    }
}

pub fn current_theme_vars() -> BTreeMap<String, String> {
    let mut vars = BTreeMap::new();
    let Some(window) = web_sys::window() else {
        return vars;
    };
    let element = document_element();
    if let Some(element) = element.as_ref() {
        if let Ok(Some(style)) = window.get_computed_style(element) {
            for name in THEME_VARS {
                if let Ok(value) = style.get_property_value(name) {
                    if !value.is_empty() {
                        vars.insert(name.to_string(), value);
                    }
                }
            }
        }
    }
    vars
}
