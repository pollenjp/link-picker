//! 選ぶ窓の Direct2D / DirectWrite レイアウト・ヒットテスト・描画エンジン。

use std::collections::HashMap;

use windows::Foundation::Numerics::Vector2 as D2D_POINT_2F;
use windows::Win32::Foundation::{D2DERR_RECREATE_TARGET, HWND};
use windows::Win32::Graphics::Direct2D::Common::{
    D2D_RECT_F, D2D_SIZE_U, D2D1_ALPHA_MODE_IGNORE, D2D1_ALPHA_MODE_PREMULTIPLIED,
    D2D1_PIXEL_FORMAT,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1_ANTIALIAS_MODE_PER_PRIMITIVE, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
    D2D1_BITMAP_PROPERTIES, D2D1_DRAW_TEXT_OPTIONS_CLIP, D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
    D2D1_ELLIPSE, D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1_FEATURE_LEVEL_DEFAULT,
    D2D1_HWND_RENDER_TARGET_PROPERTIES, D2D1_PRESENT_OPTIONS_NONE, D2D1_RENDER_TARGET_PROPERTIES,
    D2D1_RENDER_TARGET_TYPE_DEFAULT, D2D1_RENDER_TARGET_USAGE_NONE, D2D1_ROUNDED_RECT,
    D2D1CreateFactory, ID2D1Bitmap, ID2D1Factory, ID2D1HwndRenderTarget, ID2D1SolidColorBrush,
};
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FACTORY_TYPE_SHARED, DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL,
    DWRITE_FONT_WEIGHT, DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_WEIGHT_NORMAL,
    DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_CENTER,
    DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_ALIGNMENT_TRAILING, DWRITE_TEXT_METRICS,
    DWRITE_TEXT_RANGE, DWRITE_TRIMMING, DWRITE_TRIMMING_GRANULARITY_CHARACTER,
    DWRITE_WORD_WRAPPING_NO_WRAP, DWriteCreateFactory, IDWriteFactory, IDWriteTextFormat,
};
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::UI::HiDpi::SystemParametersInfoForDpi;
use windows::Win32::UI::WindowsAndMessaging::{NONCLIENTMETRICSW, SPI_GETNONCLIENTMETRICS};
use windows::core::{HSTRING, Interface, w};

use super::profile_icon::{DecodedImage, LoadedIcons, exe_key};
use super::theme::{Palette, ThemeMode, d2d_color};
use super::wide::from_wide;
use crate::browser::Browser;
use crate::desktop::Desktop;
use crate::model::{BrowserRow, DesktopRow};
use crate::picker_fmt::{
    avatar_initial, browser_row_texts, clamp_scroll, current_desktop_badge, default_avatar_color,
    desktop_row_key_badge, desktop_row_title, is_light_rgb, list_content_height, split_url,
};
use crate::text::Lang;
use crate::text::picker as text;

/// 基準ウィンドウ幅 (96 DPI 基準の DIP)。
pub const DEFAULT_WIDTH_DIP: f32 = 780.0;
const MIN_WIDTH_DIP: f32 = 540.0;
const MIN_HEIGHT_DIP: f32 = 320.0;

const PAD_X: f32 = 18.0;
const PAD_TOP: f32 = 14.0;
const URL_PILL_H: f32 = 36.0;
const HEADER_GAP: f32 = 12.0;
const BODY_TOP_GAP: f32 = 12.0;
const COL_GAP: f32 = 14.0;
const COL_HEAD_H: f32 = 22.0;
const COL_HEAD_GAP: f32 = 6.0;
const BODY_BOTTOM_GAP: f32 = 12.0;
const FOOTER_H: f32 = 54.0;

/// ブラウザ行カードの高さ (DIP)。
pub const BROWSER_ROW_H: f32 = 52.0;
/// デスクトップ行カードの高さ (DIP)。
pub const DESKTOP_ROW_H: f32 = 40.0;
/// カード間の縦余白 (DIP)。
pub const ROW_GAP: f32 = 5.0;

const SCROLLBAR_W: f32 = 4.0;
const SCROLLBAR_RESERVE: f32 = 8.0;
const BTN_W: f32 = 86.0;
const BTN_H: f32 = 32.0;
const BTN_GAP: f32 = 8.0;

const CARD_RADIUS: f32 = 10.0;
const PILL_RADIUS: f32 = 10.0;
const BADGE_SIZE: f32 = 20.0;
const AVATAR_SIZE: f32 = 34.0;
const MINI_BADGE_RADIUS: f32 = 8.5;
const MINI_ICON_SIZE: f32 = 13.0;

/// フォーカスのある列。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Column {
    Browser,
    Desktop,
}

/// マウスのヒットテスト結果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HitTarget {
    BrowserRow(usize),
    DesktopRow(usize),
    OkButton,
    CancelButton,
}

/// 現在のクライアント領域 (DIP) に対する全パーツの配置矩形。
#[derive(Debug, Clone, Copy)]
pub struct Layout {
    pub client_w: f32,
    pub url_pill: D2D_RECT_F,
    pub header_divider_y: f32,
    pub left_head: D2D_RECT_F,
    pub right_head: D2D_RECT_F,
    pub left_list: D2D_RECT_F,
    pub right_list: D2D_RECT_F,
    pub footer_divider_y: f32,
    pub footer: D2D_RECT_F,
    pub btn_cancel: D2D_RECT_F,
    pub btn_ok: D2D_RECT_F,
}

impl Layout {
    /// クライアントサイズ (DIP) からレイアウトを計算する。
    pub fn compute(client_w: f32, client_h: f32) -> Layout {
        let inner_w = (client_w - 2.0 * PAD_X).max(100.0);
        let url_pill = rect(PAD_X, PAD_TOP, inner_w, URL_PILL_H);
        let header_divider_y = url_pill.bottom + HEADER_GAP;
        let body_top = header_divider_y + BODY_TOP_GAP;

        let left_w = ((inner_w - COL_GAP) * 0.63).floor().max(80.0);
        let right_w = (inner_w - COL_GAP - left_w).max(80.0);
        let left_x = PAD_X;
        let right_x = PAD_X + left_w + COL_GAP;

        let left_head = rect(left_x, body_top, left_w, COL_HEAD_H);
        let right_head = rect(right_x, body_top, right_w, COL_HEAD_H);

        let list_top = body_top + COL_HEAD_H + COL_HEAD_GAP;
        let footer_divider_y = (client_h - FOOTER_H).max(list_top + 60.0);
        let list_h = (footer_divider_y - BODY_BOTTOM_GAP - list_top).max(40.0);

        let left_list = rect(left_x, list_top, left_w, list_h);
        let right_list = rect(right_x, list_top, right_w, list_h);

        let footer = rect(PAD_X, footer_divider_y, inner_w, FOOTER_H);
        let btn_y = footer_divider_y + (FOOTER_H - BTN_H) * 0.5;
        let btn_ok = rect(client_w - PAD_X - BTN_W, btn_y, BTN_W, BTN_H);
        let btn_cancel = rect(btn_ok.left - BTN_GAP - BTN_W, btn_y, BTN_W, BTN_H);

        Layout {
            client_w,
            url_pill,
            header_divider_y,
            left_head,
            right_head,
            left_list,
            right_list,
            footer_divider_y,
            footer,
            btn_cancel,
            btn_ok,
        }
    }

    /// ブラウザ・デスクトップ件数と画面作業領域から推奨クライアントサイズ (DIP) を計算する。
    pub fn preferred_client_size(
        browser_count: usize,
        desktop_count: usize,
        work_w_dip: f32,
        work_h_dip: f32,
    ) -> (f32, f32) {
        let width = DEFAULT_WIDTH_DIP.min((work_w_dip - 32.0).max(MIN_WIDTH_DIP));
        let browser_need = list_content_height(browser_count.clamp(4, 8), BROWSER_ROW_H, ROW_GAP);
        let desktop_need = list_content_height(desktop_count.clamp(4, 8), DESKTOP_ROW_H, ROW_GAP);
        let list_h = browser_need.max(desktop_need);
        let chrome_h = PAD_TOP
            + URL_PILL_H
            + HEADER_GAP
            + BODY_TOP_GAP
            + COL_HEAD_H
            + COL_HEAD_GAP
            + BODY_BOTTOM_GAP
            + FOOTER_H;
        let max_h = (work_h_dip - 64.0).max(MIN_HEIGHT_DIP);
        let height = (chrome_h + list_h).clamp(MIN_HEIGHT_DIP, max_h);
        (width, height)
    }

    /// 座標 `(x, y)` (DIP) にある操作対象を返す。
    pub fn hit_test(
        &self,
        x: f32,
        y: f32,
        browser_scroll: f32,
        desktop_scroll: f32,
        browser_count: usize,
        desktop_count: usize,
    ) -> Option<HitTarget> {
        if contains(self.btn_ok, x, y) {
            return Some(HitTarget::OkButton);
        }
        if contains(self.btn_cancel, x, y) {
            return Some(HitTarget::CancelButton);
        }
        if contains(self.left_list, x, y)
            && let Some(idx) = hit_list_row(
                self.left_list,
                y,
                browser_scroll,
                BROWSER_ROW_H,
                ROW_GAP,
                browser_count,
            )
        {
            return Some(HitTarget::BrowserRow(idx));
        }
        if contains(self.right_list, x, y)
            && let Some(idx) = hit_list_row(
                self.right_list,
                y,
                desktop_scroll,
                DESKTOP_ROW_H,
                ROW_GAP,
                desktop_count,
            )
        {
            return Some(HitTarget::DesktopRow(idx));
        }
        None
    }

    /// 座標 `(x, y)` (DIP) が左右どちらの列領域にあるかを返す (マウスホイール用)。
    pub fn column_at(&self, x: f32, y: f32) -> Option<Column> {
        if y < self.header_divider_y || y > self.footer_divider_y {
            return None;
        }
        if x >= self.left_list.left && x <= self.left_list.right + COL_GAP * 0.5 {
            Some(Column::Browser)
        } else if x >= self.right_list.left - COL_GAP * 0.5 && x <= self.right_list.right {
            Some(Column::Desktop)
        } else {
            None
        }
    }
}

/// 描画フレームへ渡す読み取り専用スナップショット。
pub struct ViewState<'a> {
    pub lang: Lang,
    pub url: &'a str,
    pub browsers: &'a [Browser],
    pub rows: &'a [BrowserRow],
    pub desktops: &'a [Desktop],
    pub desktop_rows: &'a [DesktopRow],
    pub focused: Column,
    pub selected_browser: usize,
    pub selected_desktop: usize,
    pub browser_scroll: f32,
    pub desktop_scroll: f32,
    pub hovered: Option<HitTarget>,
    pub pressed: Option<HitTarget>,
    pub mode: ThemeMode,
    pub palette: Palette,
}

struct TargetResources {
    rt: ID2D1HwndRenderTarget,
    brush: ID2D1SolidColorBrush,
    url_scheme_brush: ID2D1SolidColorBrush,
    url_host_brush: ID2D1SolidColorBrush,
    url_rest_brush: ID2D1SolidColorBrush,
    profile_bitmaps: Vec<Option<ID2D1Bitmap>>,
    browser_bitmaps: HashMap<String, ID2D1Bitmap>,
}

/// Direct2D / DirectWrite レンダラー。
pub struct Renderer {
    d2d: ID2D1Factory,
    dwrite: IDWriteFactory,
    fmt_url: IDWriteTextFormat,
    fmt_head: IDWriteTextFormat,
    fmt_count: IDWriteTextFormat,
    fmt_row_title: IDWriteTextFormat,
    fmt_row_sub: IDWriteTextFormat,
    fmt_badge: IDWriteTextFormat,
    fmt_avatar_initial: IDWriteTextFormat,
    fmt_mini_initial: IDWriteTextFormat,
    fmt_pill: IDWriteTextFormat,
    fmt_kbd: IDWriteTextFormat,
    fmt_hint: IDWriteTextFormat,
    fmt_btn: IDWriteTextFormat,
    decoded: Option<LoadedIcons>,
    target: Option<TargetResources>,
}

impl Renderer {
    /// デバイス非依存の Direct2D / DirectWrite リソースを初期化する。
    pub fn new(lang: Lang) -> windows::core::Result<Renderer> {
        // SAFETY: シングルスレッドの Direct2D / DirectWrite ファクトリとテキスト書式を作る。
        unsafe {
            let d2d: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let dwrite: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            let family = system_ui_font_family(lang);
            let locale = match lang {
                Lang::Ja => w!("ja-jp"),
                Lang::En => w!("en-us"),
            };

            let fmt_url = make_text_format(
                &dwrite,
                &family,
                locale,
                13.0,
                DWRITE_FONT_WEIGHT_NORMAL,
                DWRITE_TEXT_ALIGNMENT_LEADING,
                true,
            )?;
            let fmt_head = make_text_format(
                &dwrite,
                &family,
                locale,
                12.0,
                DWRITE_FONT_WEIGHT_BOLD,
                DWRITE_TEXT_ALIGNMENT_LEADING,
                true,
            )?;
            let fmt_count = make_text_format(
                &dwrite,
                &family,
                locale,
                11.5,
                DWRITE_FONT_WEIGHT_NORMAL,
                DWRITE_TEXT_ALIGNMENT_TRAILING,
                false,
            )?;
            let fmt_row_title = make_text_format(
                &dwrite,
                &family,
                locale,
                13.0,
                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                DWRITE_TEXT_ALIGNMENT_LEADING,
                true,
            )?;
            let fmt_row_sub = make_text_format(
                &dwrite,
                &family,
                locale,
                11.5,
                DWRITE_FONT_WEIGHT_NORMAL,
                DWRITE_TEXT_ALIGNMENT_LEADING,
                true,
            )?;
            let fmt_badge = make_text_format(
                &dwrite,
                &family,
                locale,
                11.0,
                DWRITE_FONT_WEIGHT_BOLD,
                DWRITE_TEXT_ALIGNMENT_CENTER,
                false,
            )?;
            let fmt_avatar_initial = make_text_format(
                &dwrite,
                &family,
                locale,
                13.5,
                DWRITE_FONT_WEIGHT_BOLD,
                DWRITE_TEXT_ALIGNMENT_CENTER,
                false,
            )?;
            let fmt_mini_initial = make_text_format(
                &dwrite,
                &family,
                locale,
                8.5,
                DWRITE_FONT_WEIGHT_BOLD,
                DWRITE_TEXT_ALIGNMENT_CENTER,
                false,
            )?;
            let fmt_pill = make_text_format(
                &dwrite,
                &family,
                locale,
                10.5,
                DWRITE_FONT_WEIGHT_BOLD,
                DWRITE_TEXT_ALIGNMENT_CENTER,
                false,
            )?;
            let fmt_kbd = make_text_format(
                &dwrite,
                &family,
                locale,
                10.5,
                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                DWRITE_TEXT_ALIGNMENT_CENTER,
                false,
            )?;
            let fmt_hint = make_text_format(
                &dwrite,
                &family,
                locale,
                11.5,
                DWRITE_FONT_WEIGHT_NORMAL,
                DWRITE_TEXT_ALIGNMENT_LEADING,
                false,
            )?;
            let fmt_btn = make_text_format(
                &dwrite,
                &family,
                locale,
                13.0,
                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                DWRITE_TEXT_ALIGNMENT_CENTER,
                false,
            )?;

            Ok(Renderer {
                d2d,
                dwrite,
                fmt_url,
                fmt_head,
                fmt_count,
                fmt_row_title,
                fmt_row_sub,
                fmt_badge,
                fmt_avatar_initial,
                fmt_mini_initial,
                fmt_pill,
                fmt_kbd,
                fmt_hint,
                fmt_btn,
                decoded: None,
                target: None,
            })
        }
    }

    /// バックグラウンドでデコード済みのアイコンを取り込み、可能なら即座に GPU ビットマップ化する。
    pub fn set_decoded_icons(&mut self, icons: LoadedIcons) {
        self.decoded = Some(icons);
        if let Some(target) = self.target.as_mut()
            && let Some(decoded) = &self.decoded
        {
            upload_bitmaps(target, decoded);
        }
    }

    /// レンダーターゲットの物理ピクセルサイズと DPI を更新する。
    pub fn resize(&mut self, width: u32, height: u32, dpi: u32) {
        if let Some(target) = self.target.as_ref() {
            let d = dpi.max(96) as f32;
            // SAFETY: 有効な HwndRenderTarget に対して DPI と物理サイズを更新する。
            unsafe {
                target.rt.SetDpi(d, d);
                if width > 0 && height > 0 {
                    let _ = target.rt.Resize(&D2D_SIZE_U { width, height });
                }
            }
        }
    }

    /// デバイス依存リソースを破棄する (`D2DERR_RECREATE_TARGET` やウィンドウ破棄時)。
    pub fn discard_target(&mut self) {
        self.target = None;
    }

    fn ensure_target(
        &mut self,
        hwnd: HWND,
        phys_w: u32,
        phys_h: u32,
        dpi: u32,
    ) -> windows::core::Result<()> {
        if self.target.is_some() {
            return Ok(());
        }
        let d = dpi.max(96) as f32;
        let rt_props = D2D1_RENDER_TARGET_PROPERTIES {
            r#type: D2D1_RENDER_TARGET_TYPE_DEFAULT,
            pixelFormat: D2D1_PIXEL_FORMAT {
                format: DXGI_FORMAT_B8G8R8A8_UNORM,
                alphaMode: D2D1_ALPHA_MODE_IGNORE,
            },
            dpiX: d,
            dpiY: d,
            usage: D2D1_RENDER_TARGET_USAGE_NONE,
            minLevel: D2D1_FEATURE_LEVEL_DEFAULT,
        };
        let hwnd_props = D2D1_HWND_RENDER_TARGET_PROPERTIES {
            hwnd,
            pixelSize: D2D_SIZE_U {
                width: phys_w.max(1),
                height: phys_h.max(1),
            },
            presentOptions: D2D1_PRESENT_OPTIONS_NONE,
        };
        // SAFETY: 有効な HWND と D2D ファクトリからレンダーターゲットと再利用ブラシを作る。
        let mut target = unsafe {
            let rt = self.d2d.CreateHwndRenderTarget(&rt_props, &hwnd_props)?;
            rt.SetDpi(d, d);
            let default_color = d2d_color(0xFF_FFFF, 1.0);
            let brush = rt.CreateSolidColorBrush(&default_color, None)?;
            let url_scheme_brush = rt.CreateSolidColorBrush(&default_color, None)?;
            let url_host_brush = rt.CreateSolidColorBrush(&default_color, None)?;
            let url_rest_brush = rt.CreateSolidColorBrush(&default_color, None)?;
            TargetResources {
                rt,
                brush,
                url_scheme_brush,
                url_host_brush,
                url_rest_brush,
                profile_bitmaps: Vec::new(),
                browser_bitmaps: HashMap::new(),
            }
        };
        if let Some(decoded) = &self.decoded {
            upload_bitmaps(&mut target, decoded);
        }
        self.target = Some(target);
        Ok(())
    }

    /// 1 フレームを描画する。`D2DERR_RECREATE_TARGET` 時はターゲットを破棄して `Ok(true)` (再描画要) を返す。
    pub fn paint(
        &mut self,
        hwnd: HWND,
        phys_w: u32,
        phys_h: u32,
        dpi: u32,
        layout: &Layout,
        state: &ViewState<'_>,
    ) -> windows::core::Result<bool> {
        if phys_w == 0 || phys_h == 0 {
            return Ok(false);
        }
        self.ensure_target(hwnd, phys_w, phys_h, dpi)?;
        let target = self.target.as_ref().expect("target initialized");

        // SAFETY: BeginDraw と EndDraw を必ず対にして Direct2D 描画を行う。
        let end_result = unsafe {
            let rt = &target.rt;
            rt.BeginDraw();
            rt.Clear(Some(&d2d_color(state.palette.window_bg, 1.0)));

            self.draw_url_header(target, layout, state);
            self.draw_divider(
                target,
                0.0,
                layout.client_w,
                layout.header_divider_y,
                state.palette.divider,
            );
            self.draw_column_header(
                target,
                layout.left_head,
                text::texts(state.lang).head_browser,
                state.rows.len(),
                state.lang,
                state.focused == Column::Browser,
                &state.palette,
            );
            self.draw_column_header(
                target,
                layout.right_head,
                text::texts(state.lang).head_desktop,
                state.desktop_rows.len(),
                state.lang,
                state.focused == Column::Desktop,
                &state.palette,
            );
            self.draw_browser_list(target, layout, state);
            self.draw_desktop_list(target, layout, state);
            self.draw_divider(
                target,
                0.0,
                layout.client_w,
                layout.footer_divider_y,
                state.palette.divider,
            );
            self.draw_footer(target, layout, state);

            rt.EndDraw(None, None)
        };

        match end_result {
            Ok(()) => Ok(false),
            Err(e) if e.code() == D2DERR_RECREATE_TARGET => {
                self.discard_target();
                Ok(true)
            }
            Err(e) => Err(e),
        }
    }

    unsafe fn draw_divider(&self, target: &TargetResources, x1: f32, x2: f32, y: f32, color: u32) {
        unsafe {
            target.brush.SetColor(&d2d_color(color, 1.0));
            target.rt.DrawLine(
                D2D_POINT_2F { x: x1, y: y + 0.5 },
                D2D_POINT_2F { x: x2, y: y + 0.5 },
                &target.brush,
                1.0,
                None,
            );
        }
    }

    unsafe fn draw_url_header(
        &self,
        target: &TargetResources,
        layout: &Layout,
        state: &ViewState<'_>,
    ) {
        let p = &state.palette;
        let r = layout.url_pill;
        let rr = rounded(r, PILL_RADIUS);
        unsafe {
            target.brush.SetColor(&d2d_color(p.url_pill_bg, 1.0));
            target.rt.FillRoundedRectangle(&rr, &target.brush);
            target.brush.SetColor(&d2d_color(p.url_pill_border, 1.0));
            target.rt.DrawRoundedRectangle(
                &inset_rounded(r, 0.5, PILL_RADIUS),
                &target.brush,
                1.0,
                None,
            );

            // 地球アイコン (14x14 DIP)
            let gx = r.left + 12.0 + 7.0;
            let gy = (r.top + r.bottom) * 0.5;
            let gr = 6.5;
            target.brush.SetColor(&d2d_color(p.accent, 1.0));
            target.rt.DrawEllipse(
                &D2D1_ELLIPSE {
                    point: D2D_POINT_2F { x: gx, y: gy },
                    radiusX: gr,
                    radiusY: gr,
                },
                &target.brush,
                1.4,
                None,
            );
            target.rt.DrawEllipse(
                &D2D1_ELLIPSE {
                    point: D2D_POINT_2F { x: gx, y: gy },
                    radiusX: gr * 0.48,
                    radiusY: gr,
                },
                &target.brush,
                1.2,
                None,
            );
            target.rt.DrawLine(
                D2D_POINT_2F { x: gx - gr, y: gy },
                D2D_POINT_2F { x: gx + gr, y: gy },
                &target.brush,
                1.2,
                None,
            );

            // 色分け URL (scheme / host / rest)
            let text_left = r.left + 12.0 + 14.0 + 9.0;
            let text_w = (r.right - 12.0 - text_left).max(16.0);
            let text_h = r.bottom - r.top;
            let wide: Vec<u16> = state.url.encode_utf16().collect();
            if let Ok(text_layout) =
                self.dwrite
                    .CreateTextLayout(&wide, &self.fmt_url, text_w, text_h)
            {
                let parts = split_url(state.url);
                let scheme_len = parts.scheme.encode_utf16().count() as u32;
                let host_len = parts.host.encode_utf16().count() as u32;
                let rest_len = parts.rest.encode_utf16().count() as u32;

                target
                    .url_scheme_brush
                    .SetColor(&d2d_color(p.text_muted, 1.0));
                target
                    .url_host_brush
                    .SetColor(&d2d_color(p.text_primary, 1.0));
                target.url_rest_brush.SetColor(&d2d_color(p.text_sub, 1.0));

                if scheme_len > 0 {
                    let range = DWRITE_TEXT_RANGE {
                        startPosition: 0,
                        length: scheme_len,
                    };
                    let _ = text_layout.SetFontSize(12.0, range);
                    if let Ok(unk) = target.url_scheme_brush.cast::<windows::core::IUnknown>() {
                        let _ = text_layout.SetDrawingEffect(&unk, range);
                    }
                }
                if host_len > 0 {
                    let range = DWRITE_TEXT_RANGE {
                        startPosition: scheme_len,
                        length: host_len,
                    };
                    let _ = text_layout.SetFontWeight(DWRITE_FONT_WEIGHT_BOLD, range);
                    if let Ok(unk) = target.url_host_brush.cast::<windows::core::IUnknown>() {
                        let _ = text_layout.SetDrawingEffect(&unk, range);
                    }
                }
                if rest_len > 0 {
                    let range = DWRITE_TEXT_RANGE {
                        startPosition: scheme_len + host_len,
                        length: rest_len,
                    };
                    if let Ok(unk) = target.url_rest_brush.cast::<windows::core::IUnknown>() {
                        let _ = text_layout.SetDrawingEffect(&unk, range);
                    }
                }

                target.brush.SetColor(&d2d_color(p.text_primary, 1.0));
                target.rt.DrawTextLayout(
                    D2D_POINT_2F {
                        x: text_left,
                        y: r.top,
                    },
                    &text_layout,
                    &target.brush,
                    D2D1_DRAW_TEXT_OPTIONS_CLIP | D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
                );
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    unsafe fn draw_column_header(
        &self,
        target: &TargetResources,
        r: D2D_RECT_F,
        title: &str,
        count: usize,
        lang: Lang,
        focused: bool,
        p: &Palette,
    ) {
        unsafe {
            let mut text_x = r.left + 4.0;
            if focused {
                let cy = (r.top + r.bottom) * 0.5;
                target.brush.SetColor(&d2d_color(p.accent, 1.0));
                target.rt.FillEllipse(
                    &D2D1_ELLIPSE {
                        point: D2D_POINT_2F {
                            x: text_x + 3.0,
                            y: cy,
                        },
                        radiusX: 3.0,
                        radiusY: 3.0,
                    },
                    &target.brush,
                );
                text_x += 12.0;
            }
            let title_color = if focused { p.accent } else { p.text_sub };
            let count_text = match lang {
                Lang::Ja => format!("{count} 件"),
                Lang::En => format!("{count}"),
            };
            let title_rect = D2D_RECT_F {
                left: text_x,
                top: r.top,
                right: (r.right - 44.0).max(text_x),
                bottom: r.bottom,
            };
            draw_text(
                &target.rt,
                &target.brush,
                &self.fmt_head,
                title,
                title_rect,
                title_color,
            );
            let count_rect = D2D_RECT_F {
                left: (r.right - 48.0).max(r.left),
                top: r.top,
                right: r.right - 4.0,
                bottom: r.bottom,
            };
            draw_text(
                &target.rt,
                &target.brush,
                &self.fmt_count,
                &count_text,
                count_rect,
                p.text_muted,
            );
        }
    }

    unsafe fn draw_browser_list(
        &self,
        target: &TargetResources,
        layout: &Layout,
        state: &ViewState<'_>,
    ) {
        let area = layout.left_list;
        let viewport_h = area.bottom - area.top;
        let content_h = list_content_height(state.rows.len(), BROWSER_ROW_H, ROW_GAP);
        let overflow = content_h > viewport_h + 0.5;
        let card_right = if overflow {
            area.right - SCROLLBAR_RESERVE
        } else {
            area.right
        };
        let scroll = clamp_scroll(state.browser_scroll, content_h, viewport_h);
        let col_focused = state.focused == Column::Browser;

        unsafe {
            target
                .rt
                .PushAxisAlignedClip(&area, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);

            for (i, row) in state.rows.iter().enumerate() {
                let top = area.top + i as f32 * (BROWSER_ROW_H + ROW_GAP) - scroll;
                let bottom = top + BROWSER_ROW_H;
                if bottom < area.top - 2.0 || top > area.bottom + 2.0 {
                    continue;
                }
                let card = D2D_RECT_F {
                    left: area.left,
                    top,
                    right: card_right,
                    bottom,
                };
                let selected = i == state.selected_browser;
                let hovered = state.hovered == Some(HitTarget::BrowserRow(i));
                let card_bg = draw_card_background(
                    &target.rt,
                    &target.brush,
                    card,
                    selected,
                    col_focused,
                    hovered,
                    state.mode,
                    &state.palette,
                );

                // 数字バッジ (1〜9)
                let badge_x = card.left + 12.0;
                let badge_y = top + (BROWSER_ROW_H - BADGE_SIZE) * 0.5;
                if i < 9 {
                    let digit = (i + 1).to_string();
                    draw_key_badge(
                        &target.rt,
                        &target.brush,
                        &self.fmt_badge,
                        rect(badge_x, badge_y, BADGE_SIZE, BADGE_SIZE),
                        &digit,
                        selected && col_focused,
                        &state.palette,
                    );
                }

                // アバター + ブラウザミニバッジ
                let browser = &state.browsers[row.browser];
                let profile = row.profile.map(|pi| &browser.profiles[pi]);
                let avatar_x = badge_x + BADGE_SIZE + 10.0;
                let avatar_y = top + (BROWSER_ROW_H - AVATAR_SIZE) * 0.5;
                let profile_bmp = target.profile_bitmaps.get(i).and_then(Option::as_ref);
                let browser_bmp = target.browser_bitmaps.get(&exe_key(&browser.exe));

                self.draw_browser_avatar(
                    target,
                    avatar_x,
                    avatar_y,
                    browser,
                    profile,
                    profile_bmp,
                    browser_bmp,
                    card_bg,
                    state.mode,
                    &state.palette,
                );

                // 2 段テキスト
                let text_left = avatar_x + AVATAR_SIZE + 11.0;
                let text_right = (card.right - 10.0).max(text_left + 16.0);
                let (title, subtitle) = browser_row_texts(browser, profile);
                match subtitle {
                    Some(sub) => {
                        draw_text(
                            &target.rt,
                            &target.brush,
                            &self.fmt_row_title,
                            &title,
                            D2D_RECT_F {
                                left: text_left,
                                top: top + 8.0,
                                right: text_right,
                                bottom: top + 27.0,
                            },
                            state.palette.text_primary,
                        );
                        draw_text(
                            &target.rt,
                            &target.brush,
                            &self.fmt_row_sub,
                            &sub,
                            D2D_RECT_F {
                                left: text_left,
                                top: top + 27.0,
                                right: text_right,
                                bottom: top + 44.0,
                            },
                            state.palette.text_sub,
                        );
                    }
                    None => {
                        draw_text(
                            &target.rt,
                            &target.brush,
                            &self.fmt_row_title,
                            &title,
                            D2D_RECT_F {
                                left: text_left,
                                top: top + 6.0,
                                right: text_right,
                                bottom: bottom - 6.0,
                            },
                            state.palette.text_primary,
                        );
                    }
                }
            }

            if overflow {
                draw_scrollbar(
                    &target.rt,
                    &target.brush,
                    area,
                    scroll,
                    content_h,
                    state.palette.scrollbar,
                );
            }

            target.rt.PopAxisAlignedClip();
        }
    }

    #[allow(clippy::too_many_arguments)]
    unsafe fn draw_browser_avatar(
        &self,
        target: &TargetResources,
        x: f32,
        y: f32,
        browser: &Browser,
        profile: Option<&crate::profile::Profile>,
        profile_bmp: Option<&ID2D1Bitmap>,
        browser_bmp: Option<&ID2D1Bitmap>,
        card_bg: u32,
        mode: ThemeMode,
        p: &Palette,
    ) {
        let cx = x + AVATAR_SIZE * 0.5;
        let cy = y + AVATAR_SIZE * 0.5;
        let r = AVATAR_SIZE * 0.5;

        unsafe {
            match profile {
                None => {
                    // 非 Chromium: ブラウザ本体の exe アイコンを大きく表示
                    let icon_rect = rect(x + 2.0, y + 2.0, AVATAR_SIZE - 4.0, AVATAR_SIZE - 4.0);
                    if let Some(bmp) = browser_bmp {
                        target.rt.DrawBitmap(
                            bmp,
                            Some(&icon_rect),
                            1.0,
                            D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
                            None,
                        );
                    } else {
                        let bg = default_avatar_color(&browser.name);
                        target.brush.SetColor(&d2d_color(bg, 1.0));
                        target
                            .rt
                            .FillRoundedRectangle(&rounded(icon_rect, 8.0), &target.brush);
                        let fg = if is_light_rgb(bg) {
                            0x11_1827
                        } else {
                            0xFF_FFFF
                        };
                        draw_text(
                            &target.rt,
                            &target.brush,
                            &self.fmt_avatar_initial,
                            &avatar_initial(&browser.name),
                            icon_rect,
                            fg,
                        );
                    }
                }
                Some(prof) => {
                    let avatar_rect = rect(x, y, AVATAR_SIZE, AVATAR_SIZE);
                    if let Some(bmp) = profile_bmp {
                        target.rt.DrawBitmap(
                            bmp,
                            Some(&avatar_rect),
                            1.0,
                            D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
                            None,
                        );
                    } else {
                        let bg = prof
                            .avatar_color
                            .unwrap_or_else(|| default_avatar_color(&prof.dir));
                        target.brush.SetColor(&d2d_color(bg, 1.0));
                        target.rt.FillEllipse(
                            &D2D1_ELLIPSE {
                                point: D2D_POINT_2F { x: cx, y: cy },
                                radiusX: r,
                                radiusY: r,
                            },
                            &target.brush,
                        );
                        let fg = if is_light_rgb(bg) {
                            0x11_1827
                        } else {
                            0xFF_FFFF
                        };
                        draw_text(
                            &target.rt,
                            &target.brush,
                            &self.fmt_avatar_initial,
                            &avatar_initial(&prof.name),
                            avatar_rect,
                            fg,
                        );
                    }

                    // ほのかな内枠リング
                    let ring_color = match mode {
                        ThemeMode::Dark => d2d_color(0xFF_FFFF, 0.16),
                        ThemeMode::Light => d2d_color(0x0F_172A, 0.10),
                    };
                    target.brush.SetColor(&ring_color);
                    target.rt.DrawEllipse(
                        &D2D1_ELLIPSE {
                            point: D2D_POINT_2F { x: cx, y: cy },
                            radiusX: r - 0.5,
                            radiusY: r - 0.5,
                        },
                        &target.brush,
                        1.0,
                        None,
                    );

                    // 右下のブラウザミニバッジ (カード背景色リング付き)
                    let bx = x + AVATAR_SIZE - 5.5;
                    let by = y + AVATAR_SIZE - 5.5;
                    target.brush.SetColor(&d2d_color(card_bg, 1.0));
                    target.rt.FillEllipse(
                        &D2D1_ELLIPSE {
                            point: D2D_POINT_2F { x: bx, y: by },
                            radiusX: MINI_BADGE_RADIUS,
                            radiusY: MINI_BADGE_RADIUS,
                        },
                        &target.brush,
                    );
                    if let Some(bmp) = browser_bmp {
                        let half = MINI_ICON_SIZE * 0.5;
                        let icon_rect = D2D_RECT_F {
                            left: bx - half,
                            top: by - half,
                            right: bx + half,
                            bottom: by + half,
                        };
                        target.rt.DrawBitmap(
                            bmp,
                            Some(&icon_rect),
                            1.0,
                            D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
                            None,
                        );
                    } else {
                        let bg = default_avatar_color(&browser.name);
                        target.brush.SetColor(&d2d_color(bg, 1.0));
                        target.rt.FillEllipse(
                            &D2D1_ELLIPSE {
                                point: D2D_POINT_2F { x: bx, y: by },
                                radiusX: 6.5,
                                radiusY: 6.5,
                            },
                            &target.brush,
                        );
                        let fg = if is_light_rgb(bg) {
                            0x11_1827
                        } else {
                            p.accent_text
                        };
                        draw_text(
                            &target.rt,
                            &target.brush,
                            &self.fmt_mini_initial,
                            &avatar_initial(&browser.name),
                            D2D_RECT_F {
                                left: bx - 6.5,
                                top: by - 6.5,
                                right: bx + 6.5,
                                bottom: by + 6.5,
                            },
                            fg,
                        );
                    }
                }
            }
        }
    }

    unsafe fn draw_desktop_list(
        &self,
        target: &TargetResources,
        layout: &Layout,
        state: &ViewState<'_>,
    ) {
        let area = layout.right_list;
        let viewport_h = area.bottom - area.top;
        let content_h = list_content_height(state.desktop_rows.len(), DESKTOP_ROW_H, ROW_GAP);
        let overflow = content_h > viewport_h + 0.5;
        let card_right = if overflow {
            area.right - SCROLLBAR_RESERVE
        } else {
            area.right
        };
        let scroll = clamp_scroll(state.desktop_scroll, content_h, viewport_h);
        let col_focused = state.focused == Column::Desktop;
        let p = &state.palette;

        unsafe {
            target
                .rt
                .PushAxisAlignedClip(&area, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);

            for (i, row) in state.desktop_rows.iter().enumerate() {
                let top = area.top + i as f32 * (DESKTOP_ROW_H + ROW_GAP) - scroll;
                let bottom = top + DESKTOP_ROW_H;
                if bottom < area.top - 2.0 || top > area.bottom + 2.0 {
                    continue;
                }
                let card = D2D_RECT_F {
                    left: area.left,
                    top,
                    right: card_right,
                    bottom,
                };
                let selected = i == state.selected_desktop;
                let hovered = state.hovered == Some(HitTarget::DesktopRow(i));
                draw_card_background(
                    &target.rt,
                    &target.brush,
                    card,
                    selected,
                    col_focused,
                    hovered,
                    state.mode,
                    p,
                );

                // 数字バッジ (desktop.number)
                let badge_x = card.left + 12.0;
                let badge_y = top + (DESKTOP_ROW_H - BADGE_SIZE) * 0.5;
                let mut text_left = badge_x;
                if let Some(digit) = desktop_row_key_badge(row, state.desktops) {
                    draw_key_badge(
                        &target.rt,
                        &target.brush,
                        &self.fmt_badge,
                        rect(badge_x, badge_y, BADGE_SIZE, BADGE_SIZE),
                        &digit,
                        selected && col_focused,
                        p,
                    );
                    text_left = badge_x + BADGE_SIZE + 9.0;
                }

                // 現在のデスクトップピル (右端に配置して長い名前でも潰れないようにする)
                let mut text_right = card.right - 10.0;
                if row.is_current && row.desktop.is_some() {
                    let pill_label = current_desktop_badge(state.lang);
                    let pill_w = 34.0;
                    let pill_h = 18.0;
                    let pill_rect = rect(
                        card.right - 10.0 - pill_w,
                        top + (DESKTOP_ROW_H - pill_h) * 0.5,
                        pill_w,
                        pill_h,
                    );
                    target.brush.SetColor(&d2d_color(p.accent_soft_bg, 1.0));
                    target
                        .rt
                        .FillRoundedRectangle(&rounded(pill_rect, pill_h * 0.5), &target.brush);
                    draw_text(
                        &target.rt,
                        &target.brush,
                        &self.fmt_pill,
                        pill_label,
                        pill_rect,
                        p.accent,
                    );
                    text_right = (pill_rect.left - 6.0).max(text_left + 16.0);
                }

                let title = desktop_row_title(row, state.desktops, state.lang);
                draw_text(
                    &target.rt,
                    &target.brush,
                    &self.fmt_row_title,
                    &title,
                    D2D_RECT_F {
                        left: text_left,
                        top: top + 4.0,
                        right: text_right,
                        bottom: bottom - 4.0,
                    },
                    p.text_primary,
                );
            }

            if overflow {
                draw_scrollbar(
                    &target.rt,
                    &target.brush,
                    area,
                    scroll,
                    content_h,
                    p.scrollbar,
                );
            }

            target.rt.PopAxisAlignedClip();
        }
    }

    unsafe fn draw_footer(&self, target: &TargetResources, layout: &Layout, state: &ViewState<'_>) {
        let p = &state.palette;
        let max_hint_x = layout.btn_cancel.left - 12.0;
        let cy = (layout.footer.top + layout.footer.bottom) * 0.5;
        let kbd_h = 19.0;
        let kbd_top = cy - kbd_h * 0.5;
        let mut x = layout.footer.left;

        unsafe {
            for (keys, label) in footer_hints(state.lang) {
                // グループ幅を先に見積もり、ボタンと重なるならそこで打ち切る
                let mut group_w = 0.0f32;
                let mut key_widths = [0.0f32; 2];
                for (idx, k) in keys.iter().enumerate() {
                    let w = measure_text_width(&self.dwrite, &self.fmt_kbd, k) + 10.0;
                    key_widths[idx] = w.max(20.0);
                    group_w += key_widths[idx] + 3.0;
                }
                let label_w = measure_text_width(&self.dwrite, &self.fmt_hint, label) + 2.0;
                group_w += label_w;

                if x + group_w > max_hint_x {
                    break;
                }

                for (idx, k) in keys.iter().enumerate() {
                    let kw = key_widths[idx];
                    let kr = rect(x, kbd_top, kw, kbd_h);
                    target.brush.SetColor(&d2d_color(p.kbd_bg, 1.0));
                    target
                        .rt
                        .FillRoundedRectangle(&rounded(kr, 4.5), &target.brush);
                    target.brush.SetColor(&d2d_color(p.kbd_border, 1.0));
                    target.rt.DrawRoundedRectangle(
                        &inset_rounded(kr, 0.5, 4.5),
                        &target.brush,
                        1.0,
                        None,
                    );
                    draw_text(
                        &target.rt,
                        &target.brush,
                        &self.fmt_kbd,
                        k,
                        kr,
                        p.text_primary,
                    );
                    x += kw + 3.0;
                }

                let lr = rect(x + 1.0, kbd_top, label_w, kbd_h);
                draw_text(
                    &target.rt,
                    &target.brush,
                    &self.fmt_hint,
                    label,
                    lr,
                    p.text_sub,
                );
                x += label_w + 11.0;
            }

            // セカンダリボタン (キャンセル / Cancel)
            let t = text::texts(state.lang);
            let cancel_pressed = state.pressed == Some(HitTarget::CancelButton)
                && state.hovered == Some(HitTarget::CancelButton);
            let cancel_hovered = state.hovered == Some(HitTarget::CancelButton);
            let cancel_bg = if cancel_pressed {
                p.btn_sec_pressed
            } else if cancel_hovered {
                p.btn_sec_hover
            } else {
                p.btn_sec_bg
            };
            target.brush.SetColor(&d2d_color(cancel_bg, 1.0));
            target
                .rt
                .FillRoundedRectangle(&rounded(layout.btn_cancel, 8.0), &target.brush);
            target.brush.SetColor(&d2d_color(p.btn_sec_border, 1.0));
            target.rt.DrawRoundedRectangle(
                &inset_rounded(layout.btn_cancel, 0.5, 8.0),
                &target.brush,
                1.0,
                None,
            );
            draw_text(
                &target.rt,
                &target.brush,
                &self.fmt_btn,
                t.cancel,
                layout.btn_cancel,
                p.text_primary,
            );

            // プライマリボタン (開く / Open)
            let ok_pressed = state.pressed == Some(HitTarget::OkButton)
                && state.hovered == Some(HitTarget::OkButton);
            let ok_hovered = state.hovered == Some(HitTarget::OkButton);
            let ok_bg = if ok_pressed {
                p.accent_btn_pressed
            } else if ok_hovered {
                p.accent_btn_hover
            } else {
                p.accent_btn
            };
            target.brush.SetColor(&d2d_color(ok_bg, 1.0));
            target
                .rt
                .FillRoundedRectangle(&rounded(layout.btn_ok, 8.0), &target.brush);
            draw_text(
                &target.rt,
                &target.brush,
                &self.fmt_btn,
                t.ok,
                layout.btn_ok,
                p.accent_text,
            );
        }
    }
}

/// 下の案内: キーと、そのキーですること。
fn footer_hints(lang: Lang) -> &'static [(&'static [&'static str], &'static str)] {
    match lang {
        Lang::Ja => &[
            (&["↑↓"], "選ぶ"),
            (&["Tab", "←→"], "列"),
            (&["1-9"], "番号"),
            (&["Enter"], "開く"),
            (&["Esc"], "キャンセル"),
        ],
        Lang::En => &[
            (&["↑↓"], "Select"),
            (&["Tab", "←→"], "List"),
            (&["1-9"], "Row"),
            (&["Enter"], "Open"),
            (&["Esc"], "Cancel"),
        ],
    }
}

fn upload_bitmaps(target: &mut TargetResources, decoded: &LoadedIcons) {
    target.profile_bitmaps.clear();
    target.profile_bitmaps.reserve(decoded.profiles.len());
    for img in &decoded.profiles {
        let bmp = img
            .as_ref()
            .and_then(|d| create_d2d_bitmap(&target.rt, d).ok());
        target.profile_bitmaps.push(bmp);
    }
    target.browser_bitmaps.clear();
    for (k, img) in &decoded.browsers {
        if let Ok(bmp) = create_d2d_bitmap(&target.rt, img) {
            target.browser_bitmaps.insert(k.clone(), bmp);
        }
    }
}

fn create_d2d_bitmap(
    rt: &ID2D1HwndRenderTarget,
    img: &DecodedImage,
) -> windows::core::Result<ID2D1Bitmap> {
    let props = D2D1_BITMAP_PROPERTIES {
        pixelFormat: D2D1_PIXEL_FORMAT {
            format: DXGI_FORMAT_B8G8R8A8_UNORM,
            alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
        },
        dpiX: 96.0,
        dpiY: 96.0,
    };
    // SAFETY: img.pixels のサイズは width * height * 4 と一致している。
    unsafe {
        rt.CreateBitmap(
            D2D_SIZE_U {
                width: img.width,
                height: img.height,
            },
            Some(img.pixels.as_ptr().cast()),
            img.width * 4,
            &props,
        )
    }
}

#[allow(clippy::too_many_arguments)]
unsafe fn draw_card_background(
    rt: &ID2D1HwndRenderTarget,
    brush: &ID2D1SolidColorBrush,
    card: D2D_RECT_F,
    selected: bool,
    col_focused: bool,
    hovered: bool,
    mode: ThemeMode,
    p: &Palette,
) -> u32 {
    let (bg, border, border_width, accent_bar) = if selected && col_focused {
        (
            p.card_selected_focused,
            Some(p.card_selected_focused_border),
            1.2,
            true,
        )
    } else if selected {
        (
            p.card_selected_unfocused,
            Some(p.card_selected_unfocused_border),
            1.0,
            false,
        )
    } else if hovered {
        (p.card_hover, None, 0.0, false)
    } else {
        let subtle_border = match mode {
            ThemeMode::Light => Some(p.divider),
            ThemeMode::Dark => None,
        };
        (p.card_bg, subtle_border, 1.0, false)
    };

    unsafe {
        brush.SetColor(&d2d_color(bg, 1.0));
        rt.FillRoundedRectangle(&rounded(card, CARD_RADIUS), brush);
        if let Some(bc) = border {
            brush.SetColor(&d2d_color(bc, 1.0));
            rt.DrawRoundedRectangle(
                &inset_rounded(card, 0.6, CARD_RADIUS),
                brush,
                border_width,
                None,
            );
        }
        if accent_bar {
            let bar = D2D_RECT_F {
                left: card.left + 3.5,
                top: card.top + 8.0,
                right: card.left + 6.5,
                bottom: card.bottom - 8.0,
            };
            brush.SetColor(&d2d_color(p.accent, 1.0));
            rt.FillRoundedRectangle(&rounded(bar, 1.5), brush);
        }
    }
    bg
}

unsafe fn draw_key_badge(
    rt: &ID2D1HwndRenderTarget,
    brush: &ID2D1SolidColorBrush,
    fmt: &IDWriteTextFormat,
    r: D2D_RECT_F,
    label: &str,
    active: bool,
    p: &Palette,
) {
    unsafe {
        if active {
            brush.SetColor(&d2d_color(p.accent_btn, 1.0));
            rt.FillRoundedRectangle(&rounded(r, 6.0), brush);
            draw_text(rt, brush, fmt, label, r, p.accent_text);
        } else {
            brush.SetColor(&d2d_color(p.kbd_bg, 1.0));
            rt.FillRoundedRectangle(&rounded(r, 6.0), brush);
            brush.SetColor(&d2d_color(p.kbd_border, 1.0));
            rt.DrawRoundedRectangle(&inset_rounded(r, 0.5, 6.0), brush, 1.0, None);
            draw_text(rt, brush, fmt, label, r, p.text_sub);
        }
    }
}

unsafe fn draw_scrollbar(
    rt: &ID2D1HwndRenderTarget,
    brush: &ID2D1SolidColorBrush,
    area: D2D_RECT_F,
    scroll: f32,
    content_h: f32,
    color: u32,
) {
    let viewport_h = area.bottom - area.top;
    if content_h <= viewport_h || viewport_h <= 0.0 {
        return;
    }
    let thumb_h = (viewport_h * (viewport_h / content_h)).clamp(24.0, viewport_h);
    let max_scroll = content_h - viewport_h;
    let ratio = if max_scroll > 0.0 {
        (scroll / max_scroll).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let thumb_y = area.top + ratio * (viewport_h - thumb_h);
    let thumb = rect(area.right - SCROLLBAR_W, thumb_y, SCROLLBAR_W, thumb_h);
    unsafe {
        brush.SetColor(&d2d_color(color, 0.72));
        rt.FillRoundedRectangle(&rounded(thumb, SCROLLBAR_W * 0.5), brush);
    }
}

unsafe fn draw_text(
    rt: &ID2D1HwndRenderTarget,
    brush: &ID2D1SolidColorBrush,
    fmt: &IDWriteTextFormat,
    text: &str,
    r: D2D_RECT_F,
    color: u32,
) {
    let wide: Vec<u16> = text.encode_utf16().collect();
    unsafe {
        brush.SetColor(&d2d_color(color, 1.0));
        rt.DrawText(
            &wide,
            fmt,
            &r,
            brush,
            D2D1_DRAW_TEXT_OPTIONS_CLIP | D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
            windows::Win32::Graphics::DirectWrite::DWRITE_MEASURING_MODE_NATURAL,
        );
    }
}

unsafe fn measure_text_width(dwrite: &IDWriteFactory, fmt: &IDWriteTextFormat, text: &str) -> f32 {
    let wide: Vec<u16> = text.encode_utf16().collect();
    unsafe {
        let Ok(layout) = dwrite.CreateTextLayout(&wide, fmt, 400.0, 40.0) else {
            return text.chars().count() as f32 * 8.0;
        };
        let mut metrics = DWRITE_TEXT_METRICS::default();
        if layout.GetMetrics(&mut metrics).is_ok() {
            metrics.widthIncludingTrailingWhitespace
        } else {
            text.chars().count() as f32 * 8.0
        }
    }
}

unsafe fn make_text_format(
    dwrite: &IDWriteFactory,
    family: &HSTRING,
    locale: windows::core::PCWSTR,
    size: f32,
    weight: DWRITE_FONT_WEIGHT,
    align: windows::Win32::Graphics::DirectWrite::DWRITE_TEXT_ALIGNMENT,
    ellipsis: bool,
) -> windows::core::Result<IDWriteTextFormat> {
    unsafe {
        let fmt = dwrite.CreateTextFormat(
            family,
            None,
            weight,
            DWRITE_FONT_STYLE_NORMAL,
            DWRITE_FONT_STRETCH_NORMAL,
            size,
            locale,
        )?;
        fmt.SetTextAlignment(align)?;
        fmt.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?;
        fmt.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
        if ellipsis {
            let sign = dwrite.CreateEllipsisTrimmingSign(&fmt)?;
            let trimming = DWRITE_TRIMMING {
                granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER,
                delimiter: 0,
                delimiterCount: 0,
            };
            fmt.SetTrimming(&trimming, Some(&sign))?;
        }
        Ok(fmt)
    }
}

fn system_ui_font_family(lang: Lang) -> HSTRING {
    let mut metrics = NONCLIENTMETRICSW {
        cbSize: std::mem::size_of::<NONCLIENTMETRICSW>() as u32,
        ..Default::default()
    };
    // SAFETY: システム UI フォントのフェイス名を読むだけ。
    let ok = unsafe {
        SystemParametersInfoForDpi(
            SPI_GETNONCLIENTMETRICS.0,
            metrics.cbSize,
            Some(&mut metrics as *mut NONCLIENTMETRICSW as *mut core::ffi::c_void),
            0,
            96,
        )
        .is_ok()
    };
    if ok {
        let face = from_wide(&metrics.lfMessageFont.lfFaceName);
        if !face.trim().is_empty() {
            return HSTRING::from(face);
        }
    }
    match lang {
        Lang::Ja => HSTRING::from("Yu Gothic UI"),
        Lang::En => HSTRING::from("Segoe UI"),
    }
}

fn rect(x: f32, y: f32, w: f32, h: f32) -> D2D_RECT_F {
    D2D_RECT_F {
        left: x,
        top: y,
        right: x + w,
        bottom: y + h,
    }
}

fn rounded(r: D2D_RECT_F, radius: f32) -> D2D1_ROUNDED_RECT {
    D2D1_ROUNDED_RECT {
        rect: r,
        radiusX: radius,
        radiusY: radius,
    }
}

fn inset_rounded(r: D2D_RECT_F, d: f32, radius: f32) -> D2D1_ROUNDED_RECT {
    D2D1_ROUNDED_RECT {
        rect: D2D_RECT_F {
            left: r.left + d,
            top: r.top + d,
            right: r.right - d,
            bottom: r.bottom - d,
        },
        radiusX: (radius - d).max(0.0),
        radiusY: (radius - d).max(0.0),
    }
}

fn contains(r: D2D_RECT_F, x: f32, y: f32) -> bool {
    x >= r.left && x <= r.right && y >= r.top && y <= r.bottom
}

fn hit_list_row(
    list_rect: D2D_RECT_F,
    y: f32,
    scroll: f32,
    item_h: f32,
    gap: f32,
    count: usize,
) -> Option<usize> {
    if count == 0 {
        return None;
    }
    let rel_y = y - list_rect.top + scroll;
    if rel_y < 0.0 {
        return None;
    }
    let stride = item_h + gap;
    let index = (rel_y / stride).floor() as usize;
    if index >= count {
        return None;
    }
    let within = rel_y - index as f32 * stride;
    (within <= item_h).then_some(index)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::placement::Rect;

    #[test]
    fn the_cursor_put_on_the_open_button_hits_it() {
        for dpi in [96u32, 120, 144, 168, 192, 288] {
            let px = |dip: f32| (dip * dpi as f32 / 96.0).round();
            let dip = |px: f32| px * 96.0 / dpi as f32;
            for rows in 1..=10 {
                let (w, h) = Layout::preferred_client_size(rows, 3, 1280.0, 672.0);
                // 窓を出すと、px に丸めたクライアントから並べ直す
                let layout = Layout::compute(dip(px(w)), dip(px(h)));
                let ok = layout.btn_ok;
                let button = Rect::inside_dip((ok.left, ok.top, ok.right, ok.bottom), dpi);
                let aim = button.aim();
                for (x, y) in [
                    (aim.x, aim.y),
                    (button.left, button.top),
                    (button.right - 1, button.bottom - 1),
                ] {
                    let hit = layout.hit_test(dip(x as f32), dip(y as f32), 0.0, 0.0, rows, 3);
                    let what = format!("{dpi} DPI, {rows} rows: ({x}, {y}) in {button:?}");
                    assert_eq!(hit, Some(HitTarget::OkButton), "{what}");
                }
            }
        }
    }

    /// `draw_footer` は、ボタンに重なる案内から後ろを黙って省く。どちらの言語でも、1 つも省かれず、ボタンの字も枠に収まる。
    #[test]
    fn the_footer_fits_in_both_languages() {
        for lang in [Lang::En, Lang::Ja] {
            let r = Renderer::new(lang).unwrap();
            // SAFETY: 字の幅を測るだけ。
            let width = |fmt: &IDWriteTextFormat, text: &str| unsafe {
                measure_text_width(&r.dwrite, fmt, text)
            };
            let layout = Layout::compute(DEFAULT_WIDTH_DIP, MIN_HEIGHT_DIP);
            let limit = layout.btn_cancel.left - 12.0;
            let mut x = layout.footer.left;
            for (keys, label) in footer_hints(lang) {
                for key in *keys {
                    x += (width(&r.fmt_kbd, key) + 10.0).max(20.0) + 3.0;
                }
                x += width(&r.fmt_hint, label) + 2.0;
                assert!(x <= limit, "{lang:?}: {label} ends at {x}, past {limit}");
                x += 11.0;
            }
            let t = text::texts(lang);
            for label in [t.ok, t.cancel] {
                let w = width(&r.fmt_btn, label);
                assert!(w + 12.0 <= BTN_W, "{lang:?}: {label} is {w} wide");
            }
        }
    }
}
