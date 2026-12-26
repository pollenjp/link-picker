//! プロファイル画像 (GAIA 等) とブラウザ exe アイコンの非同期 WIC デコード。
//!
//! ウィンドウ初回表示をブロックしないよう、1 本のバックグラウンドスレッドで画像を Premultiplied BGRA
//! 32bpp バイト列へデコードし、`PostMessageW` で UI スレッドへ通知する。`ID2D1Bitmap` の生成は UI スレッド側で行う。

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use windows::Win32::Foundation::{GENERIC_READ, HWND, LPARAM, WPARAM};
use windows::Win32::Graphics::Imaging::{
    CLSID_WICImagingFactory, GUID_WICPixelFormat32bppPBGRA, IWICBitmapSource, IWICImagingFactory,
    WICBitmapDitherTypeNone, WICBitmapInterpolationModeFant, WICBitmapPaletteTypeMedianCut,
    WICDecodeMetadataCacheOnDemand, WICRect,
};
use windows::Win32::Storage::FileSystem::FILE_FLAGS_AND_ATTRIBUTES;
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize,
};
use windows::Win32::UI::Shell::{
    ExtractIconExW, SHFILEINFOW, SHGFI_ICON, SHGFI_LARGEICON, SHGetFileInfoW,
};
use windows::Win32::UI::WindowsAndMessaging::{DestroyIcon, HICON, PostMessageW, WM_APP};
use windows::core::HSTRING;

use super::inventory;
use crate::browser::Browser;
use crate::model::BrowserRow;

/// バックグラウンド読み込み完了を UI スレッドへ知らせるカスタムメッセージ。
pub const WM_APP_ICONS_READY: u32 = WM_APP + 1;

/// プロファイルアバターのデコード先サイズ (px)。高 DPI (最大 250%+) でも鮮明に表示できる解像度。
const PROFILE_DECODE_PX: u32 = 96;

/// Premultiplied BGRA 32bpp のデコード済みピクセル配列。
#[derive(Clone)]
pub struct DecodedImage {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

/// 1 行ぶんのアイコン読み込みリクエスト (スレッド間送信可能)。
pub struct IconRequest {
    pub row_index: usize,
    pub profile_picture_path: Option<PathBuf>,
    pub browser_exe: String,
}

/// デコード済みアイコン一式。
pub struct LoadedIcons {
    /// `row_index` ごとのプロファイル画像 (無ければ None)。
    pub profiles: Vec<Option<DecodedImage>>,
    /// 正規化済み `browser_exe` ごとのブラウザ本体アイコン。
    pub browsers: HashMap<String, DecodedImage>,
}

/// 非同期読み込みの共有ハンドル (キャンセルと結果受け渡し)。
pub struct IconLoader {
    cancel: Arc<AtomicBool>,
    slot: Arc<Mutex<Option<LoadedIcons>>>,
}

impl IconLoader {
    /// 各ブラウザ行から読み込みリクエスト一覧を作る。
    pub fn build_requests(browsers: &[Browser], rows: &[BrowserRow]) -> Vec<IconRequest> {
        let local = inventory::env_dir("LOCALAPPDATA").ok();
        rows.iter()
            .enumerate()
            .map(|(row_index, row)| {
                let browser = &browsers[row.browser];
                let profile_picture_path = match (&local, browser.known, row.profile) {
                    (Some(local), Some(known), Some(pi)) => {
                        let profile = &browser.profiles[pi];
                        profile
                            .picture_file
                            .as_ref()
                            .map(|file| local.join(known.user_data).join(&profile.dir).join(file))
                    }
                    _ => None,
                };
                IconRequest {
                    row_index,
                    profile_picture_path,
                    browser_exe: browser.exe.clone(),
                }
            })
            .collect()
    }

    /// バックグラウンドスレッドを起動してアイコンを読み込み、完了したら `hwnd` へ `WM_APP_ICONS_READY` を送る。
    pub fn start(hwnd: HWND, requests: Vec<IconRequest>) -> IconLoader {
        let cancel = Arc::new(AtomicBool::new(false));
        let slot: Arc<Mutex<Option<LoadedIcons>>> = Arc::new(Mutex::new(None));

        let cancel_bg = Arc::clone(&cancel);
        let slot_bg = Arc::clone(&slot);
        let hwnd_raw = hwnd.0 as isize;

        let _ = std::thread::Builder::new()
            .name("link-picker-icons".to_string())
            .spawn(move || {
                let loaded = decode_all(&requests, &cancel_bg);
                if cancel_bg.load(Ordering::Acquire) {
                    return;
                }
                {
                    if let Ok(mut guard) = slot_bg.lock() {
                        *guard = Some(loaded);
                    }
                }
                if !cancel_bg.load(Ordering::Acquire) {
                    // SAFETY: キャンセル前のみ HWND へ通知する。破棄済みでも PostMessageW は安全に Err を返す。
                    let _ = unsafe {
                        PostMessageW(
                            Some(HWND(hwnd_raw as *mut core::ffi::c_void)),
                            WM_APP_ICONS_READY,
                            WPARAM(0),
                            LPARAM(0),
                        )
                    };
                }
            });

        IconLoader { cancel, slot }
    }

    /// 読み込み済みの結果を取り出す (まだ無ければ None)。
    pub fn take(&self) -> Option<LoadedIcons> {
        let mut guard = self.slot.lock().ok()?;
        guard.take()
    }

    /// ウィンドウ破棄時にキャンセルを立てる。
    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Release);
    }
}

impl Drop for IconLoader {
    fn drop(&mut self) {
        self.cancel();
    }
}

/// ブラウザ exe パスのキャッシュキー正規化。
pub fn exe_key(exe: &str) -> String {
    exe.trim().replace('/', r"\").to_lowercase()
}

struct MtaCom(bool);

impl MtaCom {
    fn init() -> Self {
        // SAFETY: ワーカー専用スレッドで MTA を 1 回初期化し Drop で対にする。
        let hr = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        Self(hr.is_ok())
    }
}

impl Drop for MtaCom {
    fn drop(&mut self) {
        if self.0 {
            // SAFETY: 初期化が通ったときだけ対にして呼ぶ。
            unsafe { CoUninitialize() };
        }
    }
}

struct OwnedIcon(HICON);

impl Drop for OwnedIcon {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            // SAFETY: ExtractIconExW / SHGetFileInfoW で得た HICON を解放する。
            let _ = unsafe { DestroyIcon(self.0) };
        }
    }
}

fn decode_all(requests: &[IconRequest], cancel: &AtomicBool) -> LoadedIcons {
    let mut result = LoadedIcons {
        profiles: vec![None; requests.len()],
        browsers: HashMap::new(),
    };
    if requests.is_empty() || cancel.load(Ordering::Acquire) {
        return result;
    }

    let _com = MtaCom::init();
    // SAFETY: COM 初期化済みスレッドで WIC ファクトリを作るだけ。
    let Ok(factory) = (unsafe {
        CoCreateInstance::<_, IWICImagingFactory>(
            &CLSID_WICImagingFactory,
            None,
            CLSCTX_INPROC_SERVER,
        )
    }) else {
        return result;
    };

    for req in requests {
        if cancel.load(Ordering::Acquire) {
            return result;
        }
        let key = exe_key(&req.browser_exe);
        if !result.browsers.contains_key(&key)
            && let Some(icon) = decode_exe_icon(&factory, &req.browser_exe)
        {
            result.browsers.insert(key, icon);
        }
        if cancel.load(Ordering::Acquire) {
            return result;
        }
        if let Some(path) = &req.profile_picture_path
            && let Some(img) = decode_profile_image(&factory, path)
            && req.row_index < result.profiles.len()
        {
            result.profiles[req.row_index] = Some(img);
        }
    }

    result
}

fn source_to_pbgra(
    factory: &IWICImagingFactory,
    source: &IWICBitmapSource,
) -> Option<DecodedImage> {
    // SAFETY: 有効な WIC ファクトリとソースに対してサイズ取得・変換・ピクセル読み出しを行う。
    unsafe {
        let mut width = 0u32;
        let mut height = 0u32;
        source.GetSize(&mut width, &mut height).ok()?;
        if width == 0 || height == 0 {
            return None;
        }
        let converter = factory.CreateFormatConverter().ok()?;
        converter
            .Initialize(
                source,
                &GUID_WICPixelFormat32bppPBGRA,
                WICBitmapDitherTypeNone,
                None,
                0.0,
                WICBitmapPaletteTypeMedianCut,
            )
            .ok()?;
        let stride = width.checked_mul(4)?;
        let len = usize::try_from(stride.checked_mul(height)?).ok()?;
        let mut pixels = vec![0u8; len];
        converter
            .CopyPixels(std::ptr::null(), stride, &mut pixels)
            .ok()?;
        Some(DecodedImage {
            width,
            height,
            pixels,
        })
    }
}

fn decode_profile_image(factory: &IWICImagingFactory, path: &Path) -> Option<DecodedImage> {
    if !path.is_file() {
        return None;
    }
    let wide = HSTRING::from(path.as_os_str());
    // SAFETY: WIC でファイルを開き、正方形センタークロップ・スケーリング・PBGRA 変換する。
    unsafe {
        let decoder = factory
            .CreateDecoderFromFilename(&wide, None, GENERIC_READ, WICDecodeMetadataCacheOnDemand)
            .ok()?;
        let frame = decoder.GetFrame(0).ok()?;
        let mut width = 0u32;
        let mut height = 0u32;
        frame.GetSize(&mut width, &mut height).ok()?;
        if width == 0 || height == 0 {
            return None;
        }
        let side = width.min(height);
        let crop = WICRect {
            X: ((width - side) / 2) as i32,
            Y: ((height - side) / 2) as i32,
            Width: side as i32,
            Height: side as i32,
        };
        let clipper = factory.CreateBitmapClipper().ok()?;
        clipper.Initialize(&frame, &crop).ok()?;
        let scaler = factory.CreateBitmapScaler().ok()?;
        scaler
            .Initialize(
                &clipper,
                PROFILE_DECODE_PX,
                PROFILE_DECODE_PX,
                WICBitmapInterpolationModeFant,
            )
            .ok()?;
        let mut img = source_to_pbgra(factory, &scaler.into())?;
        apply_circle_mask(&mut img.pixels, img.width, img.height);
        Some(img)
    }
}

/// Premultiplied BGRA 32bpp の正方形画像へ、アンチエイリアス付きの円形マスクを適用する。
fn apply_circle_mask(pixels: &mut [u8], width: u32, height: u32) {
    let cx = width as f32 * 0.5;
    let cy = height as f32 * 0.5;
    let radius = cx.min(cy) - 0.5;
    for y in 0..height {
        let dy = y as f32 + 0.5 - cy;
        for x in 0..width {
            let dx = x as f32 + 0.5 - cx;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist >= radius + 0.5 {
                let i = ((y * width + x) * 4) as usize;
                pixels[i..i + 4].fill(0);
            } else if dist > radius - 0.5 {
                let cov = (radius + 0.5 - dist).clamp(0.0, 1.0);
                let i = ((y * width + x) * 4) as usize;
                for c in &mut pixels[i..i + 4] {
                    *c = (*c as f32 * cov).round() as u8;
                }
            }
        }
    }
}

fn extract_exe_hicon(exe: &str) -> Option<OwnedIcon> {
    let wide = HSTRING::from(exe);
    // SAFETY: exe の埋め込みアイコンまたはシェルアイコンを取得し、OwnedIcon で確実に解放する。
    unsafe {
        let mut large = HICON::default();
        let count = ExtractIconExW(&wide, 0, Some(&mut large), None, 1);
        if count > 0 && !large.is_invalid() {
            return Some(OwnedIcon(large));
        }
        let mut sfi = SHFILEINFOW::default();
        let ok = SHGetFileInfoW(
            &wide,
            FILE_FLAGS_AND_ATTRIBUTES(0),
            Some(&mut sfi),
            std::mem::size_of::<SHFILEINFOW>() as u32,
            SHGFI_ICON | SHGFI_LARGEICON,
        );
        if ok != 0 && !sfi.hIcon.is_invalid() {
            return Some(OwnedIcon(sfi.hIcon));
        }
        None
    }
}

fn decode_exe_icon(factory: &IWICImagingFactory, exe: &str) -> Option<DecodedImage> {
    let icon = extract_exe_hicon(exe)?;
    // SAFETY: 有効な HICON から WIC ビットマップを作り PBGRA へ変換する。
    unsafe {
        let bitmap = factory.CreateBitmapFromHICON(icon.0).ok()?;
        source_to_pbgra(factory, &bitmap.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn circle_mask_clears_corners_and_preserves_center() {
        let size = 16u32;
        let mut pixels = vec![255u8; (size * size * 4) as usize];
        apply_circle_mask(&mut pixels, size, size);
        // 四隅は完全透明
        assert_eq!(&pixels[0..4], &[0, 0, 0, 0]);
        let br = ((size * size - 1) * 4) as usize;
        assert_eq!(&pixels[br..br + 4], &[0, 0, 0, 0]);
        // 中央は不透明のまま
        let center = (((size / 2) * size + (size / 2)) * 4) as usize;
        assert_eq!(&pixels[center..center + 4], &[255, 255, 255, 255]);
    }

    #[test]
    fn exe_key_normalizes_case_and_slashes() {
        assert_eq!(
            exe_key(r"  C:/Program Files/Chrome/CHROME.EXE "),
            r"c:\program files\chrome\chrome.exe"
        );
    }
}
