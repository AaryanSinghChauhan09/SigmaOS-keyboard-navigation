#![forbid(unsafe_code)]
//! SigmaOS-keyboard-navigation — keyboard layout & navigation audit.
//!
//! Reads /etc/default/keyboard, `setxkbmap -query`, and XKB
//! rules dirs; reports layout, model, options, and checks
//! navigation-relevant options (ctrl:swapcaps, etc.).

/// Parsed keyboard configuration.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct KbdConfig {
    pub model: String,
    pub layout: Vec<String>,
    pub variant: Vec<String>,
    pub options: Vec<String>,
}

/// Parse /etc/default/keyboard (KEY="value" lines).
pub fn parse_keyboard_conf(text: &str) -> KbdConfig {
    let mut c = KbdConfig::default();
    for l in text.lines() {
        let l = l.trim();
        if l.is_empty() || l.starts_with('#') {
            continue;
        }
        let Some((k, v)) = l.split_once('=') else {
            continue;
        };
        let v = v.trim().trim_matches('"').to_string();
        match k.trim() {
            "XKBMODEL" => c.model = v,
            "XKBLAYOUT" => c.layout = v.split(',').map(str::to_string).collect(),
            "XKBVARIANT" => c.variant = v.split(',').map(str::to_string).collect(),
            "XKBOPTIONS" => {
                c.options = v
                    .split(',')
                    .filter(|s| !s.is_empty())
                    .map(str::to_string)
                    .collect()
            }
            _ => {}
        }
    }
    c
}

/// Parse `setxkbmap -query` output.
pub fn parse_setxkbmap(text: &str) -> KbdConfig {
    let mut c = KbdConfig::default();
    for l in text.lines() {
        let Some((k, v)) = l.split_once(':') else {
            continue;
        };
        let v = v.trim();
        match k.trim() {
            "model" => c.model = v.to_string(),
            "layout" => c.layout = v.split(',').map(|s| s.trim().to_string()).collect(),
            "variant" => c.variant = v.split(',').map(|s| s.trim().to_string()).collect(),
            "options" => {
                c.options = v
                    .split(',')
                    .filter(|s| !s.is_empty())
                    .map(|s| s.trim().to_string())
                    .collect()
            }
            _ => {}
        }
    }
    c
}

/// Navigation-relevant XKB options we recognize.
pub const NAV_OPTIONS: &[&str] = &[
    "ctrl:swapcaps",
    "ctrl:nocaps",
    "caps:escape",
    "caps:backspace",
    "compose:rctrl",
    "compose:menu",
    "grp:alt_shift_toggle",
    "grp:ctrl_shift_toggle",
    "grp:win_space_toggle",
    "grp:caps_toggle",
    "lv3:ralt_switch",
    "lv3:menu_switch",
    "misc:typo",
    "terminate:ctrl_alt_bksp",
    "terminate:ctrl_alt_del",
];

/// Findings for accessibility/navigation.
pub fn findings(cfg: &KbdConfig) -> Vec<String> {
    let mut f = Vec::new();
    if cfg.layout.is_empty() {
        f.push("no keyboard layout configured".into());
    }
    // flag useful nav options that are absent (informational)
    let has_swapcaps = cfg
        .options
        .iter()
        .any(|o| o == "ctrl:swapcaps" || o == "ctrl:nocaps");
    if !has_swapcaps {
        f.push("no Ctrl-on-CapsLock option (ctrl:swapcaps/caps:escape) — harder navigation".into());
    }
    if !cfg.options.iter().any(|o| o.starts_with("grp:")) {
        f.push("no layout-switch hotkey (grp:*) configured".into());
    }
    if cfg.model.is_empty() {
        f.push("XKB model unset — defaults to pc101".into());
    }
    f
}

/// Effective config: prefer live setxkbmap, fall back to file.
pub fn effective(file_cfg: &KbdConfig, live: Option<&KbdConfig>) -> KbdConfig {
    live.cloned().unwrap_or_else(|| file_cfg.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_debian_kbd() {
        let c = parse_keyboard_conf("XKBMODEL=\"pc105\"\nXKBLAYOUT=\"us,de\"\nXKBVARIANT=\"\"\nXKBOPTIONS=\"grp:alt_shift_toggle,ctrl:swapcaps\"\n");
        assert_eq!(c.model, "pc105");
        assert_eq!(c.layout, vec!["us", "de"]);
        assert_eq!(c.variant, vec![""]);
        assert!(c.options.contains(&"ctrl:swapcaps".to_string()));
    }

    #[test]
    fn parse_query() {
        let c = parse_setxkbmap("rules:      evdev\nmodel:      pc105\nlayout:     us,us\nvariant:    ,\noptions:    terminate:ctrl_alt_bksp\n");
        assert_eq!(c.layout, vec!["us", "us"]);
        assert_eq!(c.options, vec!["terminate:ctrl_alt_bksp"]);
    }

    #[test]
    fn findings_nav() {
        let c = KbdConfig {
            model: "pc105".into(),
            layout: vec!["us".into()],
            variant: vec![],
            options: vec!["ctrl:swapcaps".into(), "grp:alt_shift_toggle".into()],
        };
        let f = findings(&c);
        assert!(f
            .iter()
            .all(|x| !x.contains("CapsLock") && !x.contains("hotkey")));
    }
}
