#!/usr/bin/env python3
"""Makes the animation of the READMEs (docs/images/readme-1-pick.{en,ja}.svg), in English and Japanese.

- One scene: on Desktop 2, a click on a link in a chat app brings up link-picker's window at the cursor, on the same
  desktop; the down arrow key picks a Chrome profile and Enter opens the link in that profile, on Desktop 2. A strip
  under the screen shows the three desktops, with Desktop 2 current from start to end.
- The SVG moves with CSS @keyframes only: GitHub shows README images in an <img>, without scripts or web fonts.
  Every animation runs one loop of the same length (DURATION), with no delay.
- It has its own background, so that it reads the same on GitHub's light and dark themes. It uses the viewer's fonts;
  the texts leave room for wider fonts.
- With reduced motion (prefers-reduced-motion: reduce), the animations stop and the SVG shows its plain styles: the
  frame at KEY_TIME, with link-picker's window open and a profile picked, so that nothing is lost without the motion.
  Viewers that run no CSS animations show the same frame.
- link-picker's window follows src/win/picker.rs (the layout of layout(): the URL, the two headings, the two lists,
  the hint and the two buttons, the right list 34 % of the width), with its texts (PICKER_TEXT, from src/text/picker.rs)
  and the row labels of src/model.rs and src/text/picker.rs. Its texts are in Japanese, as in the app; the English SVG adds a short gloss to the
  two headings. The chat app and the browser are drawings, not real apps; the browser has no logo.
- Names are examples only (people, chat channels, profiles); the link is https://example.com/.

To change a text or the layout, change this script and run it again; do not edit the SVGs. Standard library only.

    python3 docs/images/make_readme_svgs.py          # write the SVGs
    python3 docs/images/make_readme_svgs.py --check  # compare them instead (CI)

`--check` also fails when the README's alt text differs from the SVG's <desc>, or when a text copied from the Rust
sources is no longer found there.
"""

from __future__ import annotations

import argparse
import sys
from dataclasses import dataclass
from html import escape
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
LANGS = ("en", "ja")
NAME = "readme-1-pick"
README = {"en": ROOT / "README.md", "ja": ROOT / "README.ja.md"}

W = 880
SCREEN_H = 495  # the screen (16:9)
STRIP_H = 70  # the strip of desktops and the caption under it
H = SCREEN_H + STRIP_H
TASKBAR_H = 32
WORK_BOTTOM = SCREEN_H - TASKBAR_H  # link-picker keeps its window inside the work area

DURATION = 12.0  # seconds of one loop
KEY_TIME = 4.4  # the frame of the plain styles (reduced motion): the window open, a profile picked

# ---- fonts and colors ----

UI = (
    '"Segoe UI", "Yu Gothic UI", Meiryo, "Hiragino Sans", "Hiragino Kaku Gothic ProN", "Noto Sans CJK JP", '
    '"Noto Sans JP", system-ui, sans-serif'
)

INK = "#1a1a1a"
MUTED = "#5f6368"
LINE = "#c8ccd1"
FRAME = "#a9adb3"
TITLE_BG = "#ffffff"
FACE = "#f0f0f0"  # COLOR_BTNFACE: the background of link-picker's window
SELECT = "#0078d7"  # COLOR_HIGHLIGHT: a selected row of a ListBox
LINK = "#0f6cbd"
ACCENT = "#0f6cbd"
STRIP_BG = "#f6f8fa"
BROWSER_BAR = "#b9c3cf"  # the browser's tab strip, as the desktops' thumbnails show it
STRIP_LINE = "#d0d7de"

# ---- texts ----

# The window's texts, the formats of its rows and the share of its right list, copied from the Rust sources. The
# drawing uses them, and --check looks for SOURCES, built from them, in each file: the drawing cannot drift from the app.
PICKER_TEXT = {
    "title": "リンクを開く — link-picker",
    "head_browser": "開くブラウザ",
    "head_desktop": "開く desktop",
    "hint": "↑↓ 選ぶ　Tab・←→ 列を移る　数字 その番号の行を選ぶ　Enter 開く　Esc やめる",
    "ok": "開く",
    "cancel": "やめる",
}
FOCUS_MARK = "▶ "  # before the heading of the list with the focus
NUMBER_GAP = "  "  # between a row's number and its text
PROFILE_SEP = " · "  # between a browser and a profile
THIS_DESKTOP = "この desktop"
DESKTOP_LABEL = "デスクトップ {}"  # a desktop without a name
RIGHT_PERCENT = 34  # the right list's share of the width
SOURCES = {
    "src/text/picker.rs": [
        f'title: "{PICKER_TEXT["title"]}"',
        f'head_browser: "{PICKER_TEXT["head_browser"]}"',
        f'head_desktop: "{PICKER_TEXT["head_desktop"]}"',
        f'hint: "{PICKER_TEXT["hint"]}"',
        f'ok: "{PICKER_TEXT["ok"]}"',
        f'cancel: "{PICKER_TEXT["cancel"]}"',
        f'pub const FOCUS_MARK: &str = "{FOCUS_MARK}";',
        f'(Lang::Ja, Some(name)) => format!("{THIS_DESKTOP} ({{name}})")',
        f'Lang::Ja => format!("{DESKTOP_LABEL.format("{n}")}")',
    ],
    "src/win/picker.rs": [
        'format!("{FOCUS_MARK}{}", t.head_browser)',
        f"let right_w = (inner_w - gap) * {RIGHT_PERCENT} / 100;",
    ],
    "src/model.rs": [
        f'format!("{{}}{PROFILE_SEP}{{}}", browser.name, profile.name)',
        f'format!("{{}}{NUMBER_GAP}{{text}}", i + 1)',
        f'"{{}}{NUMBER_GAP}{{}}",\n                desktops[i].number,\n                this_desktop(lang, Some(',
    ],
    "src/desktop.rs": ["_ => desktop_n(lang, self.number)"],
}

URL = "https://example.com/"

TEXT = {
    "en": {
        "title": "link-picker: open a link in the profile and on the desktop you pick",
        "desc": (
            "Animation: on Desktop 2, a click on the link https://example.com/ in a chat app brings up link-picker's "
            "window at the cursor, on the same desktop. Its texts are in Japanese: the left list holds the browser "
            "profiles (1 Google Chrome · Work, 2 Google Chrome · Personal, 3 Microsoft Edge · Testing), the right "
            "list the desktops, with this desktop (Desktop 2) first and selected. The down arrow key moves to Google "
            "Chrome · Personal and Enter opens the link: a Chrome window of the Personal profile opens in front, on "
            "Desktop 2. The strip under the screen shows Desktops 1 to 3, with Desktop 2 current all along, though "
            "Desktop 1 has a Chrome window of its own."
        ),
        "app": "Chat",
        "channels": ("# general", "# random"),
        "msg1": ("Alex", "9:41", "Did you see the update?"),
        "msg2": ("Sam", "9:42", "Here's the page:"),
        "compose": "Message #general",
        "profiles": ("Work", "Personal", "Testing"),
        "chip": ("P", "Personal"),
        "gloss_browser": "(browser · profile)",
        "gloss_desktop": "(desktop)",
        "desktop": "Desktop {}",
        "steps": (
            "Click a link in an app on Desktop 2",
            "link-picker comes up at the cursor, on the same desktop",
            "Pick a profile (↑↓) and a desktop (Tab), then press Enter",
            "Chrome opens with that profile on Desktop 2, where you are",
        ),
        "tab": "Example Domain",
    },
    "ja": {
        "title": "link-picker: 選んだ profile と desktop でリンクを開く",
        "desc": (
            "アニメーション: desktop 2 のチャットの app で https://example.com/ のリンクを押すと、link-picker の選ぶ窓が"
            "カーソルの所に、同じ desktop で出る。左の列にブラウザの profile (1 Google Chrome · 仕事、2 Google Chrome · "
            "個人、3 Microsoft Edge · 試験)、右の列に desktop が並び、この desktop (デスクトップ 2) が先頭で選ばれている。"
            "↓ キーで Google Chrome · 個人 に移り、Enter で開くと、個人の profile の Chrome の窓が desktop 2 の手前に開く。"
            "画面の下の帯には desktop 1〜3 が並び、desktop 1 にも Chrome の窓があるが、今の desktop は初めから終わりまで "
            "2 のまま。"
        ),
        "app": "チャット",
        "channels": ("# 全体", "# 雑談"),
        "msg1": ("Alex", "9:41", "更新、見ました？"),
        "msg2": ("Sam", "9:42", "このページです:"),
        "compose": "# 全体 へのメッセージ",
        "profiles": ("仕事", "個人", "試験"),
        "chip": ("個", "個人"),
        "gloss_browser": "",
        "gloss_desktop": "",
        "desktop": DESKTOP_LABEL,
        "steps": (
            "desktop 2 の app でリンクを押す",
            "選ぶ窓が、カーソルの所に同じ desktop で出る",
            "↑↓ で profile、Tab で desktop を選び、Enter で開く",
            "選んだ profile の Chrome が、今の desktop 2 に開く",
        ),
        "tab": "Example Domain",
    },
}

# ---- the timeline (seconds) ----

T_MOVE = (0.3, 1.3)  # the cursor moves to the link
T_CLICK = 1.4
T_PICKER_IN = (1.8, 2.05)
T_DOWN = (3.3, 3.95)  # the ↓ key
T_ROW2 = 3.5  # the selection moves to row 2
T_ENTER = (5.0, 5.6)  # the Enter key
T_PICKER_OUT = (5.5, 5.7)
T_BROWSER_IN = (5.9, 6.2)
T_BROWSER_OUT = (11.55, 11.85)
T_CAPTIONS = (0.0, 1.8, 3.3, 5.9, 11.85)  # when the captions 1, 2, 3, 4 and again 1 start

# ---- the places (px) ----


@dataclass(frozen=True)
class Box:
    x: float
    y: float
    w: float
    h: float

    @property
    def right(self) -> float:
        return self.x + self.w

    @property
    def bottom(self) -> float:
        return self.y + self.h


CHAT = Box(150, 36, 470, 330)
BROWSER = Box(196, 22, 650, 424)
CURSOR_START = (720.0, 430.0)

# link-picker's window: the layout of layout() in src/win/picker.rs, at about 0.8 of its size at 96 DPI
P_CAPTION = 30
P_MARGIN, P_GAP, P_LINE, P_ITEM, P_ROWS = 10, 7, 15, 20, 4
P_CLIENT_W = 600
P_INNER_W = P_CLIENT_W - 2 * P_MARGIN
P_RIGHT_W = (P_INNER_W - P_GAP) * RIGHT_PERCENT // 100
P_LEFT_W = P_INNER_W - P_GAP - P_RIGHT_W
P_Y_URL = P_MARGIN
P_Y_HEAD = P_Y_URL + P_LINE + P_GAP
P_Y_LIST = P_Y_HEAD + P_LINE + 3
P_LIST_H = P_ROWS * P_ITEM + 3
P_Y_HINT = P_Y_LIST + P_LIST_H + P_GAP
P_BUTTON_H, P_BUTTON_W = 24, 80
P_Y_BUTTON = P_Y_HINT + P_LINE + P_GAP
P_CLIENT_H = P_Y_BUTTON + P_BUTTON_H + P_MARGIN
P_W, P_H = P_CLIENT_W, P_CAPTION + P_CLIENT_H
P_FONT = 11.5

THUMB_W, THUMB_GAP = 66.0, 26.0
THUMB_H = THUMB_W * SCREEN_H / W
THUMB_X0, THUMB_Y = 22.0, SCREEN_H + 9.0
CAPTION_X = 3 * THUMB_W + 2 * THUMB_GAP + THUMB_X0 + 44


def fmt(v: float) -> str:
    """A number as SVG writes it: at most 2 decimals, no trailing zeros."""
    s = f"{v:.2f}".rstrip("0").rstrip(".")
    return "0" if s == "-0" else s


# ---- animations ----


class Anim:
    """Collects @keyframes. Each animated element gets its own class, whose plain style is its value at KEY_TIME."""

    def __init__(self) -> None:
        self.rules: list[str] = []

    def _add(self, prop: str, stops: list[tuple[float, str, str]], plain: str | None) -> str:
        name = f"k{len(self.rules) + 1}"
        frames = []
        for t, value, timing in stops:
            frames.append(f"{fmt(t / DURATION * 100)}%{{{prop}:{value};animation-timing-function:{timing}}}")
        plain_rule = f"{prop}:{plain};" if plain is not None else ""
        self.rules.append(
            f"@keyframes {name}{{{''.join(frames)}}}\n.{name}{{{plain_rule}animation:{name} {fmt(DURATION)}s infinite}}"
        )
        return name

    def shown(self, spans: list[tuple[float, float]], fade_in: float = 0.0, fade_out: float = 0.0) -> str:
        """Opacity 1 during each span [start, end), 0 outside; fades take that long before start / after end."""
        stops: list[tuple[float, str, str]] = []

        def put(t: float, value: str, timing: str) -> None:
            t = min(max(t, 0.0), DURATION)
            if stops and stops[-1][0] == t:
                stops[-1] = (t, value, timing)
            else:
                stops.append((t, value, timing))

        put(0.0, "1" if spans[0][0] <= 0.0 else "0", "step-end")
        for start, end in spans:
            if fade_in and start > 0:
                put(start - fade_in, "0", "ease-out")
            put(start, "1", "step-end")
            if end < DURATION:
                if fade_out:
                    put(end, "1", "ease-in")
                    put(end + fade_out, "0", "step-end")
                else:
                    put(end, "0", "step-end")
        put(DURATION, stops[-1][1], "step-end")
        plain = "1" if any(s - (fade_in if s > 0 else 0) <= KEY_TIME < e for s, e in spans) else "0"
        return self._add("opacity", stops, plain)

    def moved(self, points: list[tuple[float, float, float]]) -> str:
        """translate(x, y) at each (t, x, y); it eases from one point to the next when they differ.

        The plain place goes in the element's transform attribute, not in the class: the animation's transform
        overrides the attribute, and renderers that read no CSS transforms (resvg) still find the place.
        """
        stops = []
        for i, (t, x, y) in enumerate(points):
            nxt = points[i + 1] if i + 1 < len(points) else None
            timing = "ease-in-out" if nxt and (nxt[1], nxt[2]) != (x, y) else "step-end"
            stops.append((t, f"translate({fmt(x)}px,{fmt(y)}px)", timing))
        return self._add("transform", stops, None)

    def pulse(self, at: float, length: float) -> str:
        """A ring that grows from the middle and fades out (transform-box: fill-box)."""
        a, b = at / DURATION * 100, (at + length) / DURATION * 100
        name = f"k{len(self.rules) + 1}"
        self.rules.append(
            f"@keyframes {name}{{0%{{opacity:0;transform:scale(.2);animation-timing-function:step-end}}"
            f"{fmt(a)}%{{opacity:.9;transform:scale(.2);animation-timing-function:ease-out}}"
            f"{fmt(b)}%{{opacity:0;transform:scale(1);animation-timing-function:step-end}}"
            f"100%{{opacity:0;transform:scale(1)}}}}\n"
            f".{name}{{opacity:0;transform-box:fill-box;transform-origin:50% 50%;"
            f"animation:{name} {fmt(DURATION)}s infinite}}"
        )
        return name


# ---- drawing helpers ----

DOTTED = 'stroke-dasharray="1 1"'  # the focus rectangle of a ListBox row
KEY_STROKE = 'stroke-width="1.2"'


def text(x: float, y: float, s: str, size: float = 12, fill: str = INK, weight: str = "", anchor: str = "",
         cls: str = "", extra: str = "") -> str:
    attrs = [f'x="{fmt(x)}"', f'y="{fmt(y)}"', f'font-size="{fmt(size)}"', f'fill="{fill}"']
    if weight:
        attrs.append(f'font-weight="{weight}"')
    if anchor:
        attrs.append(f'text-anchor="{anchor}"')
    if cls:
        attrs.append(f'class="{cls}"')
    if extra:
        attrs.append(extra)
    return f"<text {' '.join(attrs)}>{escape(s, quote=False)}</text>"


def rect(x: float, y: float, w: float, h: float, fill: str, stroke: str = "", rx: float = 0, extra: str = "") -> str:
    attrs = [f'x="{fmt(x)}"', f'y="{fmt(y)}"', f'width="{fmt(w)}"', f'height="{fmt(h)}"', f'fill="{fill}"']
    if rx:
        attrs.append(f'rx="{fmt(rx)}"')
    if stroke:
        attrs.append(f'stroke="{stroke}"')
    if extra:
        attrs.append(extra)
    return f"<rect {' '.join(attrs)}/>"


def caption_buttons(right: float, top: float, height: float, close_only: bool = False) -> str:
    """The minimize, maximize and close glyphs of a Windows 11 caption, drawn with lines."""
    cy = top + height / 2
    parts = []
    x = right - 23
    parts.append(f'<path d="M{fmt(x - 5)} {fmt(cy - 5)}l10 10m0-10l-10 10" stroke="{INK}" stroke-width="1"/>')
    if not close_only:
        x -= 46
        parts.append(rect(x - 5, cy - 5, 10, 10, "none", INK, 1, 'stroke-width="1"'))
        x -= 46
        parts.append(f'<path d="M{fmt(x - 5)} {fmt(cy)}h10" stroke="{INK}" stroke-width="1"/>')
    return "".join(parts)


def window_frame(b: Box, title_h: float, title_fill: str, body_fill: str) -> str:
    return (
        f'<g filter="url(#shadow)">{rect(b.x, b.y, b.w, b.h, body_fill, FRAME, 8)}</g>'
        f'<path d="M{fmt(b.x + 0.5)} {fmt(b.y + title_h)}V{fmt(b.y + 8)}a7.5 7.5 0 0 1 7.5-7.5'
        f'H{fmt(b.right - 8)}a7.5 7.5 0 0 1 7.5 7.5V{fmt(b.y + title_h)}Z" fill="{title_fill}"/>'
    )


# ---- the scene ----


def wallpaper() -> str:
    return (
        rect(0, 0, W, SCREEN_H, "url(#wall)")
        + '<path d="M-40 380C160 250 330 300 470 210S760 80 930 120V495H-40Z" fill="#ffffff" opacity=".18"/>'
        + '<path d="M-40 455C190 360 400 420 600 330S830 250 930 270V495H-40Z" fill="#ffffff" opacity=".14"/>'
    )


def taskbar() -> str:
    y = WORK_BOTTOM
    parts = [
        rect(0, y, W, TASKBAR_H, "#f3f3f3"),
        f'<path d="M0 {fmt(y + 0.5)}H{W}" stroke="#dcdcdc"/>',
    ]
    icons = ["start", "#c9d6e3", "#8b5cf6", "#e8eaed", "#f2b705"]
    x = W / 2 - (len(icons) * 34) / 2
    for icon in icons:
        cx, cy = x + 17, y + TASKBAR_H / 2
        if icon == "start":
            for dx in (-5.5, 0.5):
                for dy in (-5.5, 0.5):
                    parts.append(rect(cx + dx, cy + dy, 5, 5, ACCENT, rx=1))
        else:
            parts.append(rect(cx - 9, cy - 9, 18, 18, icon, rx=4))
        x += 34
    return "".join(parts)


def chat(t: dict) -> tuple[str, tuple[float, float]]:
    """The chat app on Desktop 2. Returns the drawing and the middle of the link."""
    b = CHAT
    side = 118
    parts = [window_frame(b, 32, "#f3f3f3", "#ffffff")]
    parts.append(rect(b.x + 1, b.y + 32, side, b.h - 33, "#eef1f5"))
    parts.append(f'<path d="M{fmt(b.x + 1)} {fmt(b.y + 32.5)}H{fmt(b.right - 1)}" stroke="#e1e4e8"/>')
    parts.append(rect(b.x + 12, b.y + 10, 12, 12, "#8b5cf6", rx=3))
    parts.append(text(b.x + 32, b.y + 21, t["app"], 12))
    parts.append(caption_buttons(b.right, b.y, 32))
    # channels
    cy = b.y + 58
    for i, name in enumerate(t["channels"]):
        if i == 0:
            parts.append(rect(b.x + 8, cy - 15, side - 16, 22, "#dfe6ef", rx=4))
        parts.append(text(b.x + 16, cy, name, 12, INK if i == 0 else MUTED, "600" if i == 0 else ""))
        cy += 26
    # messages
    mx = b.x + side + 18
    y = b.y + 66
    link_mid = (0.0, 0.0)
    for (who, when, body), color in ((t["msg1"], "#8b5cf6"), (t["msg2"], "#10b981")):
        parts.append(f'<circle cx="{fmt(mx + 14)}" cy="{fmt(y + 2)}" r="14" fill="{color}"/>')
        parts.append(text(mx + 14, y + 6.5, who[0], 12, "#ffffff", "700", "middle"))
        parts.append(text(mx + 38, y - 2, who, 12, INK, "700"))
        parts.append(text(mx + 38 + 8.5 * len(who) + 10, y - 2, when, 11, MUTED))
        parts.append(text(mx + 38, y + 17, body, 12.5))
        if who == t["msg2"][0]:
            ly = y + 38
            parts.append(text(mx + 38, ly, URL, 12.5, LINK, extra='text-decoration="underline"'))
            link_mid = (mx + 38 + 62, ly - 4)
        y += 74
    # the box to write in
    parts.append(rect(mx, b.bottom - 50, b.right - mx - 16, 34, "#ffffff", "#c8ccd1", 6))
    parts.append(text(mx + 12, b.bottom - 28.5, t["compose"], 12, "#8a8f96"))
    return "".join(parts), link_mid


def picker_box(click: tuple[float, float]) -> Box:
    """Centered on the cursor, kept inside the work area (place_at_cursor in src/win/picker.rs)."""
    x = min(max(click[0] - P_W / 2, 0), W - P_W)
    y = min(max(click[1] - P_H / 2, 0), WORK_BOTTOM - P_H)
    return Box(x, y, P_W, P_H)


def picker(t: dict, b: Box, anim: Anim) -> str:
    """link-picker's window, with the selection on row 1 and then row 2 of the left list."""
    parts = [window_frame(b, P_CAPTION, TITLE_BG, FACE)]
    # caption: the default icon, the title, the close button (WS_SYSMENU without minimize and maximize)
    parts.append(rect(b.x + 11, b.y + 9, 13, 11, "#ffffff", "#5f6368", 1.5, 'stroke-width="1"'))
    parts.append(rect(b.x + 11, b.y + 9, 13, 3, "#5f6368"))
    parts.append(text(b.x + 32, b.y + 19.5, PICKER_TEXT["title"], 12))
    parts.append(caption_buttons(b.right, b.y, P_CAPTION, close_only=True))
    cx, cy = b.x, b.y + P_CAPTION
    left_x = cx + P_MARGIN
    right_x = left_x + P_LEFT_W + P_GAP

    def base(y: float) -> float:
        return y + P_LINE - 3.5

    parts.append(text(left_x, base(cy + P_Y_URL), URL, P_FONT))
    # headings: "▶" marks the list with the focus (the left one)
    hb = f"{FOCUS_MARK}{PICKER_TEXT['head_browser']}"
    parts.append(text(left_x, base(cy + P_Y_HEAD), hb, P_FONT))
    parts.append(text(right_x, base(cy + P_Y_HEAD), PICKER_TEXT["head_desktop"], P_FONT))
    if t["gloss_browser"]:
        parts.append(text(left_x + 92, base(cy + P_Y_HEAD), t["gloss_browser"], 11, MUTED))
        parts.append(text(right_x + 76, base(cy + P_Y_HEAD), t["gloss_desktop"], 11, MUTED))
    # the lists (ListBox with WS_EX_CLIENTEDGE)
    ly = cy + P_Y_LIST
    parts.append(rect(left_x + 0.5, ly + 0.5, P_LEFT_W - 1, P_LIST_H - 1, "#ffffff", "#828790"))
    parts.append(rect(right_x + 0.5, ly + 0.5, P_RIGHT_W - 1, P_LIST_H - 1, "#ffffff", "#828790"))
    browsers = ("Google Chrome", "Google Chrome", "Microsoft Edge")
    rows = [f"{i + 1}{NUMBER_GAP}{b}{PROFILE_SEP}{name}" for i, (b, name) in enumerate(zip(browsers, t["profiles"]))]
    desktop_rows = [
        f"2{NUMBER_GAP}{THIS_DESKTOP} ({DESKTOP_LABEL.format(2)})",
        f"1{NUMBER_GAP}{DESKTOP_LABEL.format(1)}",
        f"3{NUMBER_GAP}{DESKTOP_LABEL.format(3)}",
    ]
    row_y = [ly + 2 + i * P_ITEM for i in range(len(rows))]
    on1 = anim.shown([(0.0, T_ROW2), (T_PICKER_OUT[1], DURATION)])
    on2 = anim.shown([(T_ROW2, T_PICKER_OUT[1])])
    for i, label in enumerate(rows):
        y = row_y[i]
        sel = {0: on1, 1: on2}.get(i)
        if sel:
            parts.append(
                f'<g class="{sel}">{rect(left_x + 2, y, P_LEFT_W - 4, P_ITEM, SELECT)}'
                f'{rect(left_x + 2.5, y + 0.5, P_LEFT_W - 5, P_ITEM - 1, "none", "#ffffff", 0, DOTTED)}'
                f'{text(left_x + 5, y + 14, label, P_FONT, "#ffffff")}</g>'
            )
            parts.append(f'<g class="{on2 if i == 0 else on1}">{text(left_x + 5, y + 14, label, P_FONT)}</g>')
        else:
            parts.append(text(left_x + 5, y + 14, label, P_FONT))
    for i, label in enumerate(desktop_rows):
        y = row_y[i]
        if i == 0:
            parts.append(rect(right_x + 2, y, P_RIGHT_W - 4, P_ITEM, SELECT))
        parts.append(text(right_x + 5, y + 14, label, P_FONT, "#ffffff" if i == 0 else INK))
    parts.append(text(left_x, base(cy + P_Y_HINT), PICKER_TEXT["hint"], P_FONT))
    # buttons: 開く is the default button
    by = cy + P_Y_BUTTON
    ok_x = b.right - P_MARGIN - 2 * P_BUTTON_W - P_GAP
    cancel_x = b.right - P_MARGIN - P_BUTTON_W
    parts.append(rect(ok_x + 0.5, by + 0.5, P_BUTTON_W - 1, P_BUTTON_H - 1, "#fdfdfd", "#0067c0", 4,
                      'stroke-width="1.5"'))
    parts.append(text(ok_x + P_BUTTON_W / 2, by + 16.5, PICKER_TEXT["ok"], P_FONT, INK, anchor="middle"))
    parts.append(rect(cancel_x + 0.5, by + 0.5, P_BUTTON_W - 1, P_BUTTON_H - 1, "#fdfdfd", "#c4c4c4", 4))
    parts.append(text(cancel_x + P_BUTTON_W / 2, by + 16.5, PICKER_TEXT["cancel"], P_FONT, INK, anchor="middle"))
    return "".join(parts)


def browser(t: dict) -> str:
    """A Chromium-like browser window of the picked profile (a drawing, no logo)."""
    b = BROWSER
    strip_h, bar_h = 36, 40
    parts = [window_frame(b, strip_h, "#dfe3e8", "#ffffff")]  # BROWSER_BAR, darker, in the thumbnails
    # the tab
    tx = b.x + 10
    parts.append(
        f'<path d="M{fmt(tx)} {fmt(b.y + strip_h)}q6 0 6-6V{fmt(b.y + 14)}q0-6 6-6H{fmt(tx + 206)}q6 0 6 6'
        f'V{fmt(b.y + strip_h - 6)}q0 6 6 6Z" fill="#ffffff"/>'
    )
    parts.append(f'<circle cx="{fmt(tx + 22)}" cy="{fmt(b.y + 22)}" r="6" fill="#9aa0a6"/>')
    parts.append(text(tx + 34, b.y + 26, t["tab"], 12))
    parts.append(f'<path d="M{fmt(tx + 198)} {fmt(b.y + 18)}l8 8m0-8l-8 8" stroke="{MUTED}"/>')
    parts.append(f'<path d="M{fmt(tx + 236)} {fmt(b.y + 22)}h12m-6-6v12" stroke="{MUTED}" stroke-width="1.5"/>')
    parts.append(caption_buttons(b.right, b.y, strip_h))
    # the toolbar
    ty = b.y + strip_h
    parts.append(rect(b.x + 1, ty, b.w - 2, bar_h, "#ffffff"))
    parts.append(f'<path d="M{fmt(b.x + 1)} {fmt(ty + bar_h - 0.5)}H{fmt(b.right - 1)}" stroke="#e1e4e8"/>')
    gy = ty + bar_h / 2
    parts.append(f'<path d="M{fmt(b.x + 22)} {fmt(gy)}h12m-12 0l5-5m-5 5l5 5" stroke="{MUTED}" stroke-width="1.5" fill="none"/>')
    parts.append(f'<path d="M{fmt(b.x + 60)} {fmt(gy)}h-12m12 0l-5-5m5 5l-5 5" stroke="#bdc1c6" stroke-width="1.5" fill="none"/>')
    parts.append(f'<path d="M{fmt(b.x + 88)} {fmt(gy - 5)}a6 6 0 1 0 2 4" stroke="{MUTED}" stroke-width="1.5" fill="none"/>')
    chip_w = 26 + 8.5 * len(t["chip"][1]) if t["chip"][1].isascii() else 26 + 13 * len(t["chip"][1])
    chip_x = b.right - 16 - chip_w
    parts.append(rect(b.x + 108, gy - 14, chip_x - b.x - 120, 28, "#f1f3f4", rx=14))
    parts.append(text(b.x + 124, gy + 4.5, "example.com", 12.5))
    parts.append(rect(chip_x, gy - 13, chip_w, 26, "#e8f0fe", rx=13))
    parts.append(f'<circle cx="{fmt(chip_x + 13)}" cy="{fmt(gy)}" r="10" fill="#1a73e8"/>')
    parts.append(text(chip_x + 13, gy + 4, t["chip"][0], 11, "#ffffff", "700", "middle"))
    parts.append(text(chip_x + 28, gy + 4.5, t["chip"][1], 12, "#174ea6", "600"))
    # the page
    px = b.x + 64
    py = ty + bar_h + 74
    parts.append(text(px, py, "Example Domain", 24, INK, "700"))
    for i, w in enumerate((470, 500, 210)):
        parts.append(rect(px, py + 30 + i * 22, w, 10, "#e3e5e8", rx=5))
    parts.append(rect(px, py + 112, 150, 10, "#c5d7f2", rx=5))
    return "".join(parts)


def cursor() -> str:
    """The arrow pointer, its tip at (0, 0)."""
    return (
        '<path d="M0 0V17.5L4.4 13.4 7.5 20.6 10.4 19.3 7.4 12.3H13.2Z" fill="#ffffff" stroke="#000000" '
        'stroke-width="1.1" stroke-linejoin="round"/>'
    )


def keycap(x: float, y: float, label: str, w: float) -> str:
    return (
        f'<g filter="url(#shadow)">{rect(x, y, w, 34, "#ffffff", "#9aa0a6", 6, KEY_STROKE)}</g>'
        f'{rect(x + 0.6, y + 29, w - 1.2, 4.4, "#e3e5e8", rx=2)}'
        + text(x + w / 2, y + 22, label, 15, INK, "600", "middle")
    )


def thumb_windows(boxes: list[tuple[Box, str, str]], x0: float, y0: float, anim_cls: list[str]) -> str:
    """Windows drawn small in a desktop's thumbnail: (box, body color, title bar color)."""
    k = THUMB_W / W
    parts = []
    for (b, fill, bar), cls in zip(boxes, anim_cls):
        x, y, w, h = x0 + b.x * k, y0 + b.y * k, b.w * k, b.h * k
        r = rect(x, y, w, h, fill, "#6b7280", 1.2, 'stroke-width=".6"') + rect(x + 0.3, y + 0.3, w - 0.6, 3.2, bar, rx=1)
        parts.append(f'<g class="{cls}">{r}</g>' if cls else r)
    return "".join(parts)


def strip(t: dict, anim: Anim, picker_at: Box, picker_on: str, browser_on: str, captions: list[str]) -> str:
    """The desktops under the screen (Desktop 2 is current) and the caption of each step."""
    parts = [
        rect(0, SCREEN_H, W, STRIP_H, STRIP_BG),
        f'<path d="M0 {fmt(SCREEN_H + 0.5)}H{W}" stroke="{STRIP_LINE}"/>',
    ]
    for n in (1, 2, 3):
        x = THUMB_X0 + (n - 1) * (THUMB_W + THUMB_GAP)
        y = THUMB_Y
        parts.append(f'<g clip-path="url(#thumb{n})">{rect(x, y, THUMB_W, THUMB_H, "url(#wall)")}')
        if n == 1:
            parts.append(thumb_windows([(Box(60, 30, 600, 400), "#ffffff", BROWSER_BAR)], x, y, [""]))
        elif n == 2:
            parts.append(
                thumb_windows(
                    [(CHAT, "#ffffff", "#c9b8f5"), (picker_at, FACE, TITLE_BG), (BROWSER, "#ffffff", BROWSER_BAR)],
                    x,
                    y,
                    ["", picker_on, browser_on],
                )
            )
        else:
            parts.append(thumb_windows([(Box(260, 70, 520, 330), "#ffffff", "#f3f3f3")], x, y, [""]))
        parts.append("</g>")
        current = n == 2
        parts.append(
            rect(x - 1, y - 1, THUMB_W + 2, THUMB_H + 2, "none", ACCENT if current else "#9aa0a6", 4,
                 f'stroke-width="{2.4 if current else 1}"')
        )
        parts.append(
            text(x + THUMB_W / 2, y + THUMB_H + 15, t["desktop"].format(n), 11, ACCENT if current else MUTED,
                 "700" if current else "", "middle")
        )
    # the caption of each step
    cy = SCREEN_H + STRIP_H / 2
    parts.append(f'<path d="M{fmt(CAPTION_X - 22)} {fmt(SCREEN_H + 12)}V{fmt(SCREEN_H + STRIP_H - 12)}" '
                 f'stroke="{STRIP_LINE}"/>')
    for i, (step, cls) in enumerate(zip(t["steps"], captions)):
        parts.append(
            f'<g class="{cls}"><circle cx="{fmt(CAPTION_X + 11)}" cy="{fmt(cy)}" r="11" fill="{ACCENT}"/>'
            + text(CAPTION_X + 11, cy + 4.5, str(i + 1), 12.5, "#ffffff", "700", "middle")
            + text(CAPTION_X + 30, cy + 5, step, 14.5, INK)
            + "</g>"
        )
    return "".join(parts)


def scene(lang: str) -> str:
    t = TEXT[lang]
    anim = Anim()
    chat_svg, link = chat(t)
    at = picker_box(link)

    picker_on = anim.shown([(T_PICKER_IN[1], T_PICKER_OUT[0])], fade_in=T_PICKER_IN[1] - T_PICKER_IN[0],
                           fade_out=T_PICKER_OUT[1] - T_PICKER_OUT[0])
    browser_on = anim.shown([(T_BROWSER_IN[1], T_BROWSER_OUT[0])], fade_in=T_BROWSER_IN[1] - T_BROWSER_IN[0],
                            fade_out=T_BROWSER_OUT[1] - T_BROWSER_OUT[0])
    thumb_picker = anim.shown([(T_PICKER_IN[0], T_PICKER_OUT[1])])
    thumb_browser = anim.shown([(T_BROWSER_IN[0], T_BROWSER_OUT[1])])
    starts = list(T_CAPTIONS)
    spans = [[(starts[0], starts[1]), (starts[4], DURATION)], [(starts[1], starts[2])], [(starts[2], starts[3])],
             [(starts[3], starts[4])]]
    captions = [anim.shown(s) for s in spans]
    cursor_at = anim.moved(
        [
            (0.0, *CURSOR_START),
            (T_MOVE[0], *CURSOR_START),
            (T_MOVE[1], *link),
            (DURATION, *link),
        ],
    )
    ripple = anim.pulse(T_CLICK, 0.45)
    down = anim.shown([(T_DOWN[0] + 0.08, T_DOWN[1])], fade_in=0.08, fade_out=0.12)
    enter = anim.shown([(T_ENTER[0] + 0.08, T_ENTER[1])], fade_in=0.08, fade_out=0.12)

    picker_svg = picker(t, at, anim)
    key_y = at.bottom + 18
    body = [
        '<g clip-path="url(#screen)">',
        wallpaper(),
        chat_svg,
        f'<g class="{picker_on}">{picker_svg}</g>',
        f'<g class="{browser_on}">{browser(t)}</g>',
        taskbar(),
        f'<g class="{down}">{keycap(W / 2 - 20, key_y, "↓", 40)}</g>',
        f'<g class="{enter}">{keycap(W / 2 - 36, key_y, "Enter", 72)}</g>',
        f'<circle class="{ripple}" cx="{fmt(link[0])}" cy="{fmt(link[1])}" r="18" fill="none" stroke="{ACCENT}" '
        'stroke-width="3"/>',
        f'<g class="{cursor_at}" transform="translate({fmt(link[0])} {fmt(link[1])})">{cursor()}</g>',
        "</g>",
        strip(t, anim, at, thumb_picker, thumb_browser, captions),
    ]
    thumbs = "".join(
        f'<clipPath id="thumb{n}">'
        f'{rect(THUMB_X0 + (n - 1) * (THUMB_W + THUMB_GAP), THUMB_Y, THUMB_W, THUMB_H, "#000", rx=3)}</clipPath>'
        for n in (1, 2, 3)
    )
    style = "\n".join(
        [
            f"text{{font-family:{UI}}}",
            *anim.rules,
            "@media (prefers-reduced-motion:reduce){*{animation:none!important}}",
        ]
    )
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}" role="img" '
        'aria-labelledby="title desc" xml:space="preserve">\n'
        "<!-- Made by docs/images/make_readme_svgs.py: change the script, not this file -->\n"
        f'<title id="title">{escape(t["title"], quote=False)}</title>\n'
        f'<desc id="desc">{escape(t["desc"], quote=False)}</desc>\n'
        f"<style>\n{style}\n</style>\n"
        '<defs><linearGradient id="wall" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#d6e6f7"/>'
        '<stop offset="1" stop-color="#7ea7d8"/></linearGradient>'
        '<filter id="shadow" x="-10%" y="-10%" width="120%" height="130%"><feDropShadow dx="0" dy="3" '
        'stdDeviation="5" flood-color="#000" flood-opacity=".28"/></filter>'
        f'<clipPath id="screen">{rect(0, 0, W, SCREEN_H, "#000")}</clipPath>{thumbs}</defs>\n'
        + rect(0, 0, W, H, STRIP_BG)
        + "\n"
        + "\n".join(body)
        + "\n</svg>\n"
    )


# ---- files and checks ----


def svg_path(lang: str) -> Path:
    return HERE / f"{NAME}.{lang}.svg"


def readme_image(lang: str) -> str:
    """The README's image line: the alt is the SVG's <desc>."""
    return f"![{TEXT[lang]['desc']}](docs/images/{NAME}.{lang}.svg)"


def check_sources() -> list[str]:
    problems = []
    for rel, needles in SOURCES.items():
        body = (ROOT / rel).read_text(encoding="utf-8")
        for needle in needles:
            if needle not in body:
                problems.append(f"{rel}: not found: {needle}")
    return problems


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--check", action="store_true", help="compare the SVGs and the READMEs with the script instead")
    args = parser.parse_args()
    for lang in LANGS:
        for s in (TEXT[lang]["desc"],):
            if any(c in s for c in "[]\n"):
                print(f"{lang}: the alt text must not contain [, ] or a line break", file=sys.stderr)
                return 1
    if not args.check:
        for lang in LANGS:
            svg_path(lang).write_text(scene(lang), encoding="utf-8", newline="\n")
            print(f"wrote {svg_path(lang).relative_to(ROOT)}")
        return 0
    problems = check_sources()
    for lang in LANGS:
        path = svg_path(lang)
        if not path.exists() or path.read_text(encoding="utf-8") != scene(lang):
            problems.append(f"{path.relative_to(ROOT)}: differs from the script's output (run the script)")
        readme = README[lang].read_text(encoding="utf-8")
        if readme_image(lang) not in readme:
            problems.append(f"{README[lang].relative_to(ROOT)}: no image line whose alt is the SVG's <desc>:\n"
                            f"  {readme_image(lang)}")
    for p in problems:
        print(p, file=sys.stderr)
    if problems:
        return 1
    print("the README images match the script")
    return 0


if __name__ == "__main__":
    sys.exit(main())
