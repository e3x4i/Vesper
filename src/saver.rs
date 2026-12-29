use crate::cef;
use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};

#[derive(Clone, Copy, PartialEq, Eq, serde::Serialize, Debug, Default)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Off,
    Freeze,
    Moderate,
    #[default]
    Balanced,
    Maximum,
}

impl<'de> serde::Deserialize<'de> for Mode {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let v = serde_json::Value::deserialize(d)?;
        Ok(match v.as_str() {
            Some("off") => Mode::Off,
            Some("freeze") => Mode::Freeze,
            Some("moderate") => Mode::Moderate,
            Some("maximum") => Mode::Maximum,
            _ => Mode::Balanced,
        })
    }
}

impl Mode {
    pub fn minutes(self, pressure: bool) -> Option<u64> {
        let (regular, high) = match self {
            Mode::Moderate => (60, 15),
            Mode::Balanced => (30, 5),
            Mode::Maximum => (10, 1),
            _ => return None,
        };
        Some(if pressure { high } else { regular })
    }
}

pub fn host(input: &str) -> Option<String> {
    let s = input
        .trim()
        .trim_start_matches("[*.]")
        .trim_start_matches("*.");
    if s.is_empty()
        || s.len() > 8192
        || s.contains(['\\', '@', '*'])
        || s.chars().any(char::is_whitespace)
    {
        return None;
    }
    let url = if s.contains("://") {
        s.to_string()
    } else {
        format!("https://{s}")
    };
    if !cef::is_site(&url) {
        return None;
    }
    let name = url::Url::parse(&url)
        .ok()?
        .host_str()?
        .trim_end_matches('.')
        .to_ascii_lowercase();
    if name.is_empty() || name.contains("..") || name.starts_with('.') || name.len() > 253 {
        return None;
    }
    Some(name)
}

pub fn matches_site(url: &str, exceptions: &[String]) -> bool {
    let Some(name) = url::Url::parse(url)
        .ok()
        .and_then(|u| u.host_str().map(|h| h.trim_end_matches('.').to_owned()))
    else {
        return true;
    };
    exceptions.iter().any(|e| {
        name == *e
            || name
                .strip_suffix(e.as_str())
                .is_some_and(|p| p.ends_with('.'))
    })
}

pub fn pressure() -> bool {
    let mut m = MEMORYSTATUSEX::default();
    m.dwLength = std::mem::size_of_val(&m) as _;
    unsafe { GlobalMemoryStatusEx(&mut m) != 0 && m.dwMemoryLoad >= 85 }
}
