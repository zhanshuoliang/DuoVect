//! Optional Tauri 2 module for the approved DuoVect A assets.
//! Place next to tray_icon.rs and register under the same desktop cfg.
//! Keep TrayVisualState::from_runtime and the tray menu handlers in the application.
use crate::tray_icon::TrayVisualState;
use tauri::image::Image;

/// `dark` describes the actual taskbar, not the app theme.
/// `px` is the physical tray slot size. Pass 64 if it is unavailable.
pub(crate) fn tray_image(state: TrayVisualState, dark: bool, px: u32) -> Image<'static> {
    use TrayVisualState::*;
    match (state, dark) {
        (Open, false) => match px {
            16 => tauri::include_image!("icons/tray/on-light/16px/Open.png"),
            20 => tauri::include_image!("icons/tray/on-light/20px/Open.png"),
            24 => tauri::include_image!("icons/tray/on-light/24px/Open.png"),
            32 => tauri::include_image!("icons/tray/on-light/32px/Open.png"),
            40 => tauri::include_image!("icons/tray/on-light/40px/Open.png"),
            48 => tauri::include_image!("icons/tray/on-light/48px/Open.png"),
            _ => tauri::include_image!("icons/tray/on-light/64px/Open.png"),
        },
        (Open, true) => match px {
            16 => tauri::include_image!("icons/tray/on-dark/16px/Open.png"),
            20 => tauri::include_image!("icons/tray/on-dark/20px/Open.png"),
            24 => tauri::include_image!("icons/tray/on-dark/24px/Open.png"),
            32 => tauri::include_image!("icons/tray/on-dark/32px/Open.png"),
            40 => tauri::include_image!("icons/tray/on-dark/40px/Open.png"),
            48 => tauri::include_image!("icons/tray/on-dark/48px/Open.png"),
            _ => tauri::include_image!("icons/tray/on-dark/64px/Open.png"),
        },
        (OpenTun, false) => match px {
            16 => tauri::include_image!("icons/tray/on-light/16px/OpenTun.png"),
            20 => tauri::include_image!("icons/tray/on-light/20px/OpenTun.png"),
            24 => tauri::include_image!("icons/tray/on-light/24px/OpenTun.png"),
            32 => tauri::include_image!("icons/tray/on-light/32px/OpenTun.png"),
            40 => tauri::include_image!("icons/tray/on-light/40px/OpenTun.png"),
            48 => tauri::include_image!("icons/tray/on-light/48px/OpenTun.png"),
            _ => tauri::include_image!("icons/tray/on-light/64px/OpenTun.png"),
        },
        (OpenTun, true) => match px {
            16 => tauri::include_image!("icons/tray/on-dark/16px/OpenTun.png"),
            20 => tauri::include_image!("icons/tray/on-dark/20px/OpenTun.png"),
            24 => tauri::include_image!("icons/tray/on-dark/24px/OpenTun.png"),
            32 => tauri::include_image!("icons/tray/on-dark/32px/OpenTun.png"),
            40 => tauri::include_image!("icons/tray/on-dark/40px/OpenTun.png"),
            48 => tauri::include_image!("icons/tray/on-dark/48px/OpenTun.png"),
            _ => tauri::include_image!("icons/tray/on-dark/64px/OpenTun.png"),
        },
        (Verifying, false) => match px {
            16 => tauri::include_image!("icons/tray/on-light/16px/Verifying.png"),
            20 => tauri::include_image!("icons/tray/on-light/20px/Verifying.png"),
            24 => tauri::include_image!("icons/tray/on-light/24px/Verifying.png"),
            32 => tauri::include_image!("icons/tray/on-light/32px/Verifying.png"),
            40 => tauri::include_image!("icons/tray/on-light/40px/Verifying.png"),
            48 => tauri::include_image!("icons/tray/on-light/48px/Verifying.png"),
            _ => tauri::include_image!("icons/tray/on-light/64px/Verifying.png"),
        },
        (Verifying, true) => match px {
            16 => tauri::include_image!("icons/tray/on-dark/16px/Verifying.png"),
            20 => tauri::include_image!("icons/tray/on-dark/20px/Verifying.png"),
            24 => tauri::include_image!("icons/tray/on-dark/24px/Verifying.png"),
            32 => tauri::include_image!("icons/tray/on-dark/32px/Verifying.png"),
            40 => tauri::include_image!("icons/tray/on-dark/40px/Verifying.png"),
            48 => tauri::include_image!("icons/tray/on-dark/48px/Verifying.png"),
            _ => tauri::include_image!("icons/tray/on-dark/64px/Verifying.png"),
        },
        (Tripped, false) => match px {
            16 => tauri::include_image!("icons/tray/on-light/16px/Tripped.png"),
            20 => tauri::include_image!("icons/tray/on-light/20px/Tripped.png"),
            24 => tauri::include_image!("icons/tray/on-light/24px/Tripped.png"),
            32 => tauri::include_image!("icons/tray/on-light/32px/Tripped.png"),
            40 => tauri::include_image!("icons/tray/on-light/40px/Tripped.png"),
            48 => tauri::include_image!("icons/tray/on-light/48px/Tripped.png"),
            _ => tauri::include_image!("icons/tray/on-light/64px/Tripped.png"),
        },
        (Tripped, true) => match px {
            16 => tauri::include_image!("icons/tray/on-dark/16px/Tripped.png"),
            20 => tauri::include_image!("icons/tray/on-dark/20px/Tripped.png"),
            24 => tauri::include_image!("icons/tray/on-dark/24px/Tripped.png"),
            32 => tauri::include_image!("icons/tray/on-dark/32px/Tripped.png"),
            40 => tauri::include_image!("icons/tray/on-dark/40px/Tripped.png"),
            48 => tauri::include_image!("icons/tray/on-dark/48px/Tripped.png"),
            _ => tauri::include_image!("icons/tray/on-dark/64px/Tripped.png"),
        },
        (DailyOnly, false) => match px {
            16 => tauri::include_image!("icons/tray/on-light/16px/DailyOnly.png"),
            20 => tauri::include_image!("icons/tray/on-light/20px/DailyOnly.png"),
            24 => tauri::include_image!("icons/tray/on-light/24px/DailyOnly.png"),
            32 => tauri::include_image!("icons/tray/on-light/32px/DailyOnly.png"),
            40 => tauri::include_image!("icons/tray/on-light/40px/DailyOnly.png"),
            48 => tauri::include_image!("icons/tray/on-light/48px/DailyOnly.png"),
            _ => tauri::include_image!("icons/tray/on-light/64px/DailyOnly.png"),
        },
        (DailyOnly, true) => match px {
            16 => tauri::include_image!("icons/tray/on-dark/16px/DailyOnly.png"),
            20 => tauri::include_image!("icons/tray/on-dark/20px/DailyOnly.png"),
            24 => tauri::include_image!("icons/tray/on-dark/24px/DailyOnly.png"),
            32 => tauri::include_image!("icons/tray/on-dark/32px/DailyOnly.png"),
            40 => tauri::include_image!("icons/tray/on-dark/40px/DailyOnly.png"),
            48 => tauri::include_image!("icons/tray/on-dark/48px/DailyOnly.png"),
            _ => tauri::include_image!("icons/tray/on-dark/64px/DailyOnly.png"),
        },
        (Stopped, false) => match px {
            16 => tauri::include_image!("icons/tray/on-light/16px/Stopped.png"),
            20 => tauri::include_image!("icons/tray/on-light/20px/Stopped.png"),
            24 => tauri::include_image!("icons/tray/on-light/24px/Stopped.png"),
            32 => tauri::include_image!("icons/tray/on-light/32px/Stopped.png"),
            40 => tauri::include_image!("icons/tray/on-light/40px/Stopped.png"),
            48 => tauri::include_image!("icons/tray/on-light/48px/Stopped.png"),
            _ => tauri::include_image!("icons/tray/on-light/64px/Stopped.png"),
        },
        (Stopped, true) => match px {
            16 => tauri::include_image!("icons/tray/on-dark/16px/Stopped.png"),
            20 => tauri::include_image!("icons/tray/on-dark/20px/Stopped.png"),
            24 => tauri::include_image!("icons/tray/on-dark/24px/Stopped.png"),
            32 => tauri::include_image!("icons/tray/on-dark/32px/Stopped.png"),
            40 => tauri::include_image!("icons/tray/on-dark/40px/Stopped.png"),
            48 => tauri::include_image!("icons/tray/on-dark/48px/Stopped.png"),
            _ => tauri::include_image!("icons/tray/on-dark/64px/Stopped.png"),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use TrayVisualState::*;

    #[test]
    fn tray_assets_preserve_all_states() {
        for dark in [false, true] {
            for (state, light_rgb, dark_rgb) in [
                (Open, 0x00865Eu32, 0x22D398u32),
                (OpenTun, 0x00865Eu32, 0x22D398u32),
                (Verifying, 0xC06500u32, 0xFFAD29u32),
                (Tripped, 0xDB333Au32, 0xFF5D60u32),
                (DailyOnly, 0x2768E1u32, 0x599BFFu32),
                (Stopped, 0x64748Bu32, 0x9DAFC3u32),
            ] {
                for px in [16, 20, 24, 32, 40, 48, 64] {
                    let img = tray_image(state, dark, px);
                    assert_eq!((img.width(), img.height()), (px, px));
                    assert_eq!(img.rgba().len(), (px * px * 4) as usize);
                    assert_eq!(img.rgba()[3], 0);
                }
                let img = tray_image(state, dark, 64);
                let pixel = |x: usize, y: usize| -> [u8; 4] {
                    let n = 4 * (64 * y + x);
                    img.rgba()[n..n + 4].try_into().unwrap()
                };
                let [_, r, g, b] = if dark { dark_rgb } else { light_rgb }.to_be_bytes();
                assert_eq!(pixel(24, 14), [r, g, b, 255]);
                assert_eq!(pixel(40, 41), [r, g, b, 255]);
                assert_eq!(pixel(14, 22)[3], 0, "keep the original left gap");
                assert_eq!(pixel(26, 35)[3], 0, "keep the V clear");
                let dot = pixel(54, 54);
                match state {
                    OpenTun => assert_eq!(
                        dot,
                        if dark {
                            [56, 189, 248, 255]
                        } else {
                            [5, 122, 204, 255]
                        }
                    ),
                    Stopped => assert_eq!(
                        dot,
                        if dark {
                            [255, 93, 96, 255]
                        } else {
                            [219, 51, 58, 255]
                        }
                    ),
                    _ => assert_eq!(dot[3], 0),
                }
            }
        }
    }
}
