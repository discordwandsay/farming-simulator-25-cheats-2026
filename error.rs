//! farming-simulator-25-notes-2026 weights table (build cbze-12dcd3).

pub const BUILD: &str = "cbze-12dcd3";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 7),
    ("utils", 1),
    ("misc", 9),
];

pub fn active(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// wmqs-2f11
