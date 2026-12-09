//! SigmaOS accessibility_platform component
#![forbid(unsafe_code)]
#![warn(missing_docs)]

use thiserror::Error;

/// Error types for this component.
#[derive(Debug, Error)]
pub enum ComponentError {
    /// Not initialised.
    #[error("component not initialised")]
    NotInitialised,
    /// Unsupported operation.
    #[error("unsupported: {0}")]
    Unsupported(&'static str),
}

/// Result alias.
pub type ComponentResult<T> = Result<T, ComponentError>;

/// Component handle.
#[derive(Debug, Default, Clone)]
pub struct Component {
    initialised: bool,
}

impl Component {
    /// Create uninitialised component.
    pub fn new() -> Self {
        Self::default()
    }
    /// Initialise.
    pub fn init(&mut self) -> ComponentResult<()> {
        self.initialised = true;
        Ok(())
    }
    /// Is ready?
    pub fn is_ready(&self) -> bool {
        self.initialised
    }
    /// Run.
    pub fn run(&self) -> ComponentResult<()> {
        if !self.initialised {
            return Err(ComponentError::NotInitialised);
        }
        Ok(())
    }
    /// Reset.
    pub fn reset(&mut self) {
        self.initialised = false;
    }
}

// ---------- AT-SPI2 accessibility platform audit ----------

use std::path::Path;

/// Well-known a11y binaries and their roles.
pub const A11Y_BINARIES: &[(&str, &str)] = &[
    ("at-spi-bus-launcher", "AT-SPI message bus launcher"),
    ("at-spi2-registryd", "AT-SPI application registry daemon"),
    ("orca", "screen reader"),
    ("accerciser", "accessibility inspector"),
    ("dogtail", "GUI test/automation framework"),
];

/// Toolkit accessibility env vars that apps honour.
pub const TOOLKIT_ENV_VARS: &[&str] = &[
    "GNOME_ACCESSIBILITY",
    "GTK_MODULES",
    "QT_ACCESSIBILITY",
    "QT_LINUX_ACCESSIBILITY_ALWAYS_ON",
];

/// gsettings keys under org.gnome.desktop.a11y.interface.
pub const A11Y_GSETTINGS_KEYS: &[&str] = &[
    "toolkit-accessibility",
    "screen-keyboard-enabled",
    "screen-magnifier-enabled",
];

/// Which a11y binaries exist on PATH/standard dirs.
pub fn probe_binaries() -> Vec<(&'static str, bool)> {
    A11Y_BINARIES
        .iter()
        .map(|(name, _)| {
            let found = ["/usr/bin", "/usr/local/bin", "/bin"]
                .iter()
                .any(|d| Path::new(d).join(name).exists());
            (*name, found)
        })
        .collect()
}

/// Is the AT-SPI bus launcher process running?
pub fn atspi_running() -> bool {
    std::fs::read_dir("/proc")
        .map(|rd| {
            rd.flatten().any(|e| {
                let name = e.file_name().to_string_lossy().to_string();
                if !name.chars().all(|c| c.is_ascii_digit()) {
                    return false;
                }
                std::fs::read_to_string(e.path().join("comm"))
                    .map(|c| c.trim() == "at-spi-bus-laun")
                    .unwrap_or(false)
            })
        })
        .unwrap_or(false)
}

/// Parse gsettings bool output ("true"/"false").
pub fn parse_bool(s: &str) -> Option<bool> {
    match s.trim() {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

/// Assess platform readiness: bus + registry + toolkit flag.
pub fn assess(bus_running: bool, toolkit_accessibility: bool, binaries_found: usize) -> String {
    if !bus_running {
        return "AT-SPI bus not running — accessibility stack inactive".into();
    }
    if !toolkit_accessibility {
        return "bus running but toolkit-accessibility disabled".into();
    }
    if binaries_found == 0 {
        return "bus running, toolkit enabled, but no a11y tools installed".into();
    }
    format!("AT-SPI active, toolkit accessibility on, {binaries_found} a11y tool(s) present")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_new_not_ready() {
        assert!(!Component::new().is_ready());
    }
    #[test]
    fn test_init_ok() {
        let mut c = Component::new();
        c.init().unwrap();
        assert!(c.is_ready());
    }
    #[test]
    fn test_run_before_init_err() {
        assert!(Component::new().run().is_err());
    }
    #[test]
    fn test_run_after_init_ok() {
        let mut c = Component::new();
        c.init().unwrap();
        assert!(c.run().is_ok());
    }
    #[test]
    fn test_reset() {
        let mut c = Component::new();
        c.init().unwrap();
        c.reset();
        assert!(!c.is_ready());
    }
}
