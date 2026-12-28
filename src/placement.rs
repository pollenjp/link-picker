//! 選ぶ窓の出し方のうち、数だけで決まるもの: 窓の置き場所・「開く」の上へカーソルを動かす先・出たばかりの窓のボタンが
//! マウスの押し下げを聞かない間 (設計 `docs/superpowers/specs/2026-12-28-open-button-at-cursor-design.md`)。
//!
//! 画面・窓・カーソルの読み書きは `win::picker` がする。座標はどれも物理 px。

/// 点。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Point {
    /// 横。
    pub x: i32,
    /// 縦。
    pub y: i32,
}

/// 矩形 (右の端と下の端の px は含まない)。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    /// 左の端。
    pub left: i32,
    /// 上の端。
    pub top: i32,
    /// 右の端。
    pub right: i32,
    /// 下の端。
    pub bottom: i32,
}

impl Rect {
    /// DIP の矩形 `(left, top, right, bottom)` の内側に収まる px の矩形。端の px を押しても、DIP に戻すと矩形の中になる。
    pub fn inside_dip((left, top, right, bottom): (f32, f32, f32, f32), dpi: u32) -> Rect {
        let scale = dpi.max(96) as f32 / 96.0;
        Rect {
            left: (left * scale).ceil() as i32,
            top: (top * scale).ceil() as i32,
            right: (right * scale).floor() as i32,
            bottom: (bottom * scale).floor() as i32,
        }
    }

    /// `by` だけずらした矩形。
    pub fn offset(self, by: Point) -> Rect {
        Rect {
            left: self.left + by.x,
            top: self.top + by.y,
            right: self.right + by.x,
            bottom: self.bottom + by.y,
        }
    }

    /// `p` が中にあるか。
    pub fn contains(self, p: Point) -> bool {
        p.x >= self.left && p.x < self.right && p.y >= self.top && p.y < self.bottom
    }

    /// ボタンの中で、カーソルを置く所: 上下の真ん中の、右の端から上下と同じだけ内側。
    ///
    /// 真ん中に置くと、カーソルの形がボタンの字を隠す。ここなら字が読め、どの向きにも真ん中と同じだけ余裕がある。
    pub fn aim(self) -> Point {
        let half = (self.bottom - self.top) / 2;
        Point {
            x: self.right - half,
            y: self.top + half,
        }
    }
}

/// 窓の左上: 窓の真ん中をカーソルに合わせ、作業領域からはみ出す分は内へ寄せる (`open-button-at-cursor` が off)。
pub fn centered(cursor: Point, work: Rect, width: i32, height: i32) -> Point {
    Point {
        x: (cursor.x - width / 2).clamp(work.left, (work.right - width).max(work.left)),
        y: (cursor.y - height / 2).clamp(work.top, (work.bottom - height).max(work.top)),
    }
}

/// 窓の左上: `button` (窓の左上から) の [`Rect::aim`] をカーソルに合わせ、作業領域からはみ出す分は内へ寄せる
/// (`open-button-at-cursor` が on)。寄せるとボタンがカーソルから外れうるので、カーソルを [`cursor_to`] で動かす。
pub fn button_at_cursor(cursor: Point, work: Rect, width: i32, height: i32, button: Rect) -> Point {
    let aim = button.aim();
    Point {
        x: fit(
            cursor.x - aim.x,
            (work.left, work.right),
            width,
            button.right,
        ),
        y: fit(
            cursor.y - aim.y,
            (work.top, work.bottom),
            height,
            button.bottom,
        ),
    }
}

/// 1 つの軸で、長さ `size` の窓を `wanted` に近い所で `lo..hi` に収める。窓の方が長ければ `lo` にそろえ、ボタンの終わり
/// `button_end` (窓の初めから) が `hi` を越えるなら、越える分だけ手前へずらす (ボタンが作業領域の外に出て押せなくならないように)。
fn fit(wanted: i32, (lo, hi): (i32, i32), size: i32, button_end: i32) -> i32 {
    if size <= hi - lo {
        wanted.clamp(lo, hi - size)
    } else {
        lo.min(hi - button_end)
    }
}

/// カーソルを `button` (画面の座標) の上へ動かす先。もう上にあれば None (動かさない)。
pub fn cursor_to(cursor: Point, button: Rect) -> Option<Point> {
    (!button.contains(cursor)).then(|| button.aim())
}

/// 出たばかりの窓のボタンを、窓を見て押したのではない押し下げから守る。
///
/// リンクをダブルクリックすると、1 打目で窓が出て、2 打目がカーソルの下の「開く」に当たりうる。2 打目は 1 打目から
/// `double_click` のうちに来るので、その間の押し下げを捨てる。窓が遅く出たときのために、出てから `double_click` の半分
/// (見て反応するのにかかるほどの長さ) の間も捨てる。
///
/// 時刻はどれも `GetTickCount` の ms で、49.7 日で 0 に戻る。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PressGuard {
    /// リンクを押した時刻 (起きたときに読んだ、最後の入力の時刻)。
    pub clicked: u32,
    /// 窓を出した時刻。
    pub shown: u32,
    /// Windows のダブルクリックの間隔 (`GetDoubleClickTime`)。
    pub double_click: u32,
}

impl PressGuard {
    /// `pressed` に来た押し下げを捨てるか。
    pub fn ignores(&self, pressed: u32) -> bool {
        pressed.wrapping_sub(self.clicked) < self.double_click
            || pressed.wrapping_sub(self.shown) < self.double_click / 2
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(x: i32, y: i32) -> Point {
        Point { x, y }
    }

    fn r(left: i32, top: i32, right: i32, bottom: i32) -> Rect {
        Rect {
            left,
            top,
            right,
            bottom,
        }
    }

    /// 行の少ないときの選ぶ窓 (クライアントが 780x391 DIP) と、窓の左上からの「開く」。
    struct Picker {
        width: i32,
        height: i32,
        ok: Rect,
    }

    fn picker(dpi: u32) -> Picker {
        // 窓の枠と題の帯 (AdjustWindowRectExForDpi の値)
        let (side, top) = match dpi {
            96 => (8, 31),
            120 => (9, 38),
            144 => (11, 45),
            168 => (12, 52),
            192 => (13, 58),
            _ => panic!("no frame for {dpi} DPI"),
        };
        let px = |dip: f32| (dip * dpi as f32 / 96.0).round() as i32;
        Picker {
            width: px(780.0) + 2 * side,
            height: px(391.0) + top + side,
            ok: Rect::inside_dip((676.0, 348.0, 762.0, 380.0), dpi).offset(p(side, top)),
        }
    }

    /// 窓を出したときの、窓の左上と、動かした後のカーソル。
    fn open(cursor: Point, work: Rect, w: &Picker) -> (Point, Point) {
        let at = button_at_cursor(cursor, work, w.width, w.height, w.ok);
        (at, cursor_to(cursor, w.ok.offset(at)).unwrap_or(cursor))
    }

    fn assert_on_button(cursor: Point, work: Rect, w: &Picker) {
        let (at, after) = open(cursor, work, w);
        let window = r(at.x, at.y, at.x + w.width, at.y + w.height);
        let what = format!("cursor {cursor:?}, work {work:?}: window {window:?}, then {after:?}");
        assert!(w.ok.offset(at).contains(after), "not on the button: {what}");
        assert!(
            window.left >= work.left
                && window.top >= work.top
                && window.right <= work.right
                && window.bottom <= work.bottom,
            "out of the work area: {what}"
        );
        let clamped = w.ok.aim().x + at.x != cursor.x || w.ok.aim().y + at.y != cursor.y;
        assert!(clamped || after == cursor, "moved for nothing: {what}");
    }

    const FULL_HD: Rect = Rect {
        left: 0,
        top: 0,
        right: 1920,
        bottom: 1032,
    };

    #[test]
    fn in_the_middle_the_button_comes_to_the_cursor() {
        let w = picker(96);
        assert_eq!((w.width, w.height), (796, 430));
        assert_eq!(w.ok, r(684, 379, 770, 411));
        assert_eq!(w.ok.aim(), p(754, 395));
        let cursor = p(960, 516);
        let (at, after) = open(cursor, FULL_HD, &w);
        assert_eq!(at, p(960 - 754, 516 - 395));
        assert_eq!(after, cursor, "the cursor stays where the link was clicked");
    }

    #[test]
    fn at_the_corners_the_cursor_moves_onto_the_button() {
        let w = picker(96);
        // 左上: 窓は作業領域の左上に寄り、カーソルは右下の「開く」へ
        assert_eq!(open(p(0, 0), FULL_HD, &w), (p(0, 0), p(754, 395)));
        // 右上
        let right = 1920 - 796;
        assert_eq!(
            open(p(1919, 0), FULL_HD, &w),
            (p(right, 0), p(right + 754, 395))
        );
        // 左下と右下 (タスクバーの上でリンクを押したことにする)
        let bottom = 1032 - 430;
        assert_eq!(
            open(p(0, 1079), FULL_HD, &w),
            (p(0, bottom), p(754, bottom + 395))
        );
        assert_eq!(
            open(p(1919, 1079), FULL_HD, &w),
            (p(right, bottom), p(right + 754, bottom + 395))
        );
    }

    #[test]
    fn near_an_edge_the_cursor_stays_while_it_is_on_the_button() {
        let w = picker(96);
        // 窓の下の端が作業領域にそろい、カーソルは「開く」の真ん中より 10 px 下に残る
        let cursor = p(1200, 1032 - 430 + 395 + 10);
        let (at, after) = open(cursor, FULL_HD, &w);
        assert_eq!(at, p(1200 - 754, 1032 - 430));
        assert_eq!(after, cursor);
        // さらに下で「開く」から外れると、動く
        let (_, after) = open(p(1200, 1032 - 430 + 395 + 16), FULL_HD, &w);
        assert_eq!(after, p(1200, 1032 - 430 + 395));
    }

    #[test]
    fn on_the_button_anywhere_at_any_dpi() {
        // (作業領域, DPI): 主画面・左に負の座標の画面・上に負の座標の画面・タスクバーが左と上・縦長の画面
        let screens = [
            (FULL_HD, 96),
            (r(-2560, -180, 0, 1212), 144),
            (r(300, -2160, 4140, -84), 192),
            (r(62, 0, 1920, 1080), 120),
            (r(0, 60, 2560, 1600), 168),
            (r(1920, -400, 3000, 1472), 96),
        ];
        for (work, dpi) in screens {
            let w = picker(dpi);
            // 作業領域の外 (タスクバーの上など) も含む格子の点
            for i in 0..=20 {
                for j in 0..=20 {
                    let across = work.right - work.left + 160;
                    let down = work.bottom - work.top + 160;
                    let cursor = p(
                        work.left - 80 + across * i / 20,
                        work.top - 80 + down * j / 20,
                    );
                    assert_on_button(cursor, work, &w);
                }
            }
        }
    }

    #[test]
    fn a_window_larger_than_the_work_area_keeps_the_button_in_it() {
        // 1280x720 の画面の 200%: 作業領域は 640x312 DIP、窓は幅も高さも入らない
        let w = picker(192);
        let work = r(0, 0, 1280, 624);
        assert!(w.width > 1280 && w.height > 624);
        for cursor in [p(0, 0), p(640, 300), p(1279, 719)] {
            let (at, after) = open(cursor, work, &w);
            let ok = w.ok.offset(at);
            assert!(ok.contains(after), "{cursor:?}: {after:?} in {ok:?}");
            assert_eq!((ok.right, ok.bottom), (1280, 624), "{cursor:?}");
        }
        // 縦だけ入らず、「開く」は入る: 今までと同じく上にそろえる
        let work = r(0, 0, 1920, w.ok.bottom + 4);
        let (at, after) = open(p(1000, 100), work, &w);
        assert_eq!(at.y, 0);
        assert!(w.ok.offset(at).contains(after));
        // ボタンより小さい作業領域でも落ちない
        button_at_cursor(p(5, 5), r(0, 0, 10, 10), w.width, w.height, w.ok);
    }

    #[test]
    fn off_centers_the_window_as_before() {
        let (w, h) = (796, 430);
        assert_eq!(centered(p(960, 516), FULL_HD, w, h), p(562, 301));
        assert_eq!(centered(p(0, 0), FULL_HD, w, h), p(0, 0));
        assert_eq!(centered(p(1919, 1079), FULL_HD, w, h), p(1124, 602));
        // 負の座標の画面
        let left = r(-2560, -180, 0, 1212);
        assert_eq!(centered(p(-10, -100), left, w, h), p(-796, -180));
        // 入らない窓は左上にそろえる
        assert_eq!(centered(p(300, 200), r(0, 40, 640, 352), w, h), p(0, 40));
    }

    #[test]
    fn every_px_of_the_button_is_inside_its_dips() {
        // 行の数と窓の大きさの丸めで、DIP の端は半端な値になる
        for (left, top) in [(676.0, 348.0), (676.4, 348.2), (675.7, 575.9)] {
            for dpi in [96, 120, 144, 168, 192, 288] {
                let (right, bottom) = (left + 86.0, top + 32.0);
                let px = Rect::inside_dip((left, top, right, bottom), dpi);
                let dip = |v: i32| v as f32 * 96.0 / dpi as f32;
                assert!(dip(px.left) >= left && dip(px.right - 1) <= right, "{dpi}");
                assert!(dip(px.top) >= top && dip(px.bottom - 1) <= bottom, "{dpi}");
                let size = (px.right - px.left, px.bottom - px.top);
                let want = (86 * dpi as i32 / 96, 32 * dpi as i32 / 96);
                assert!(size.0 >= want.0 - 1 && size.1 >= want.1 - 1, "{dpi}");
                assert!(px.contains(px.aim()));
            }
        }
    }

    #[test]
    fn the_second_press_of_a_double_click_is_ignored() {
        let guard = PressGuard {
            clicked: 10_000,
            shown: 10_150,
            double_click: 500,
        };
        assert!(guard.ignores(10_150), "as the window comes up");
        assert!(guard.ignores(10_499), "the slowest double click");
        assert!(!guard.ignores(10_500), "0.35 s after the window came up");
        assert!(!guard.ignores(60_000));
    }

    #[test]
    fn a_press_on_its_way_when_a_slow_window_comes_up_is_ignored() {
        let guard = PressGuard {
            clicked: 10_000,
            shown: 12_000,
            double_click: 500,
        };
        assert!(guard.ignores(12_000));
        assert!(guard.ignores(12_249));
        assert!(!guard.ignores(12_250));
    }

    #[test]
    fn the_guard_follows_the_double_click_time_and_the_tick_wraps() {
        let slow = PressGuard {
            clicked: 0,
            shown: 100,
            double_click: 900,
        };
        assert!(slow.ignores(899));
        assert!(!slow.ignores(900));
        let wraps = PressGuard {
            clicked: u32::MAX - 99,
            shown: u32::MAX,
            double_click: 500,
        };
        assert!(wraps.ignores(399));
        assert!(!wraps.ignores(400));
    }
}
