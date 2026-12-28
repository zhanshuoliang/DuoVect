//! DuoVect system tray icon state mapping & OS taskbar theme/DPI selector.
//!
//! Uses the finalized DuoVect Variant A ("嵌合") pre-rendered RGBA PNG assets via `crate::tray_assets`
//! across 2 taskbar themes (`on-light`, `on-dark`) × 6 runtime states × 7 physical pixel tiers
//! (`16`, `20`, `24`, `32`, `40`, `48`, `64` px):
//! - `Open`:      Green (`#00865E` on light / `#22D398` on dark)
//! - `OpenTun`:   Green + blue corner badge (`#057ACC` / `#38BDF8`)
//! - `Verifying`: Amber (`#C06500` / `#FFAD29`)
//! - `Tripped`:   Red (`#DB333A` / `#FF5D60`)
//! - `DailyOnly`: Blue (`#2768E1` / `#599BFF`)
//! - `Stopped`:   Slate gray + red corner badge (`#64748B`+`#DB333A` / `#9DAFC3`+`#FF5D60`)

use tauri::image::Image;

pub const TRAY_PX_TIERS: [u32; 7] = [16, 20, 24, 32, 40, 48, 64];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TrayVisualState {
    Open,
    OpenTun,
    Verifying,
    Tripped,
    DailyOnly,
    Stopped,
}

impl TrayVisualState {
    pub fn from_runtime(gate_state: &str, core_running: bool, tun_active: bool) -> Self {
        if !core_running || gate_state == "core_stopped" {
            return Self::Stopped;
        }
        match gate_state {
            "open" if tun_active => Self::OpenTun,
            "open" => Self::Open,
            "tripped" => Self::Tripped,
            "verifying" | "recovering" => Self::Verifying,
            "unconfigured" => Self::DailyOnly,
            _ => Self::Stopped,
        }
    }
}

/// Snap any physical tray slot size (in pixels) to the closest pre-rendered asset tier.
/// Returns `64` when size is unknown (`0`).
pub fn snap_tray_px(raw_px: u32) -> u32 {
    if raw_px == 0 {
        return 64;
    }
    let mut best = TRAY_PX_TIERS[0];
    let mut best_diff = raw_px.abs_diff(best);
    for &tier in &TRAY_PX_TIERS[1..] {
        let diff = raw_px.abs_diff(tier);
        if diff < best_diff || (diff == best_diff && tier > best) {
            best = tier;
            best_diff = diff;
        }
    }
    best
}

/// Detect whether the OS system taskbar / menu bar is dark (independent of in-app theme).
pub fn detect_taskbar_is_dark() -> bool {
    #[cfg(windows)]
    {
        use winreg::{enums::HKEY_CURRENT_USER, RegKey};
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        if let Ok(key) = hkcu.open_subkey("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize") {
            if let Ok(val) = key.get_value::<u32, _>("SystemUsesLightTheme") {
                return val == 0;
            }
        }
        true
    }
    #[cfg(target_os = "macos")]
    {
        use std::process::{Command, Stdio};
        Command::new("/usr/bin/defaults")
            .args(["read", "-g", "AppleInterfaceStyle"])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .output()
            .ok()
            .map(|out| {
                out.status.success()
                    && String::from_utf8_lossy(&out.stdout)
                        .trim()
                        .eq_ignore_ascii_case("Dark")
            })
            .unwrap_or(false)
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        true
    }
}

/// Detect the physical small-icon slot size of the OS tray (snapped to an exact asset tier).
pub fn detect_tray_slot_px() -> u32 {
    #[cfg(windows)]
    {
        #[link(name = "user32")]
        extern "system" {
            fn GetSystemMetrics(n_index: i32) -> i32;
        }
        const SM_CXSMICON: i32 = 49;
        let sm = unsafe { GetSystemMetrics(SM_CXSMICON) };
        if sm > 0 {
            return snap_tray_px(sm as u32);
        }
        64
    }
    #[cfg(not(windows))]
    {
        64
    }
}

/// Return the current OS `(taskbar_is_dark, snapped_physical_px)` tuple for tray caching & rendering.
pub fn current_tray_style() -> (bool, u32) {
    (detect_taskbar_is_dark(), detect_tray_slot_px())
}

/// Load the approved DuoVect tray asset for an explicit `(state, taskbar_is_dark, physical_px)`.
pub fn icon_for_state_styled(state: TrayVisualState, taskbar_is_dark: bool, physical_px: u32) -> Image<'static> {
    crate::tray_assets::tray_image(state, taskbar_is_dark, snap_tray_px(physical_px))
}

/// Convenience helper using the live OS taskbar theme and DPI slot size.
#[allow(dead_code)]
pub fn icon_for_state(state: TrayVisualState) -> Image<'static> {
    let (dark, px) = current_tray_style();
    icon_for_state_styled(state, dark, px)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_runtime_states_with_core_stopped_precedence() {
        assert_eq!(TrayVisualState::from_runtime("open", false, true), TrayVisualState::Stopped);
        assert_eq!(TrayVisualState::from_runtime("core_stopped", true, true), TrayVisualState::Stopped);
        assert_eq!(TrayVisualState::from_runtime("open", true, false), TrayVisualState::Open);
        assert_eq!(TrayVisualState::from_runtime("open", true, true), TrayVisualState::OpenTun);
        assert_eq!(TrayVisualState::from_runtime("verifying", true, false), TrayVisualState::Verifying);
        assert_eq!(TrayVisualState::from_runtime("recovering", true, true), TrayVisualState::Verifying);
        assert_eq!(TrayVisualState::from_runtime("tripped", true, true), TrayVisualState::Tripped);
        assert_eq!(TrayVisualState::from_runtime("unconfigured", true, false), TrayVisualState::DailyOnly);
        assert_eq!(TrayVisualState::from_runtime("unknown", true, false), TrayVisualState::Stopped);
    }

    #[test]
    fn snaps_physical_tray_sizes_to_exact_asset_tiers() {
        assert_eq!(snap_tray_px(0), 64);
        assert_eq!(snap_tray_px(16), 16);
        assert_eq!(snap_tray_px(20), 20);
        assert_eq!(snap_tray_px(24), 24);
        assert_eq!(snap_tray_px(32), 32);
        assert_eq!(snap_tray_px(40), 40);
        assert_eq!(snap_tray_px(48), 48);
        assert_eq!(snap_tray_px(64), 64);
        // Intermediate DPI values snap cleanly to nearest tier (ties prefer higher resolution)
        assert_eq!(snap_tray_px(18), 20);
        assert_eq!(snap_tray_px(22), 24);
        assert_eq!(snap_tray_px(28), 32);
        assert_eq!(snap_tray_px(96), 64);
    }
}
