//! exe に埋めたアプリアイコン (resource ID 1) を読み込む。

use windows::Win32::Foundation::HINSTANCE;
use windows::Win32::UI::WindowsAndMessaging::{
    GetSystemMetrics, HICON, IMAGE_ICON, LR_DEFAULTCOLOR, LR_SHARED, LoadImageW, SM_CXICON,
    SM_CXSMICON, SM_CYICON, SM_CYSMICON,
};
use windows::core::PCWSTR;

/// `build.rs` が exe に埋めたアイコンの resource ID (`1 ICON "assets/icon.ico"`)。
const APP_ICON_ID: u16 = 1;

/// 窓の class (`WNDCLASSEXW`) に付ける大小のアイコン `(hIcon, hIconSm)`。
/// 読み込めなければ `HICON::default()` (システム既定) を返す。
pub fn load_app_icons(instance: HINSTANCE) -> (HICON, HICON) {
    let resource = PCWSTR(usize::from(APP_ICON_ID) as *const u16);
    let load = |cx_metric, cy_metric| {
        // SAFETY: 自分の exe の resource を LR_SHARED で読むだけ (解放不要)。
        unsafe {
            let cx = GetSystemMetrics(cx_metric);
            let cy = GetSystemMetrics(cy_metric);
            LoadImageW(
                Some(instance),
                resource,
                IMAGE_ICON,
                cx,
                cy,
                LR_DEFAULTCOLOR | LR_SHARED,
            )
            .map(|h| HICON(h.0))
            .unwrap_or_default()
        }
    };
    (load(SM_CXICON, SM_CYICON), load(SM_CXSMICON, SM_CYSMICON))
}
