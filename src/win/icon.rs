//! exe に埋めたアプリアイコン (resource ID 1) を読み込む。

use windows::Win32::Foundation::HINSTANCE;
use windows::Win32::UI::WindowsAndMessaging::{
    GetSystemMetrics, HICON, IDI_APPLICATION, IMAGE_ICON, LR_DEFAULTCOLOR, LR_SHARED, LoadIconW,
    LoadImageW, SM_CXICON, SM_CXSMICON, SM_CYICON, SM_CYSMICON,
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

/// トレイアイコン用の小さいアイコン。exe の resource ID 1 を試し、無ければ `IDI_APPLICATION` にフォールバックする。
pub fn load_tray_icon(instance: HINSTANCE) -> HICON {
    let (_, small) = load_app_icons(instance);
    if !small.is_invalid() {
        return small;
    }
    // SAFETY: システム既定の共有アイコンを読むだけ (解放不要)。
    unsafe { LoadIconW(None, IDI_APPLICATION).unwrap_or_default() }
}
