//! 仮想デスクトップ (desktop) の id と名前。
//!
//! レジストリの `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\VirtualDesktops` の
//! `VirtualDesktopIDs` は 16 バイトの GUID の連なり (並びは Task View と同じ)、`CurrentVirtualDesktop` は
//! 今の desktop の GUID。どちらも GUID をメモリの並び (Data1〜Data3 は little endian) で持つ。

use std::fmt;

use crate::text::Lang;
use crate::text::picker::desktop_n;

/// GUID。値の並びは `windows::core::GUID::to_u128` と同じ (Data1 が上位)。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Guid(pub u128);

impl Guid {
    /// レジストリのバイト列 (メモリの並び) から作る。
    pub fn from_bytes_le(bytes: [u8; 16]) -> Guid {
        let [a0, a1, a2, a3, b0, b1, c0, c1, d @ ..] = bytes;
        let data1 = u32::from_le_bytes([a0, a1, a2, a3]);
        let data2 = u16::from_le_bytes([b0, b1]);
        let data3 = u16::from_le_bytes([c0, c1]);
        let data4 = u64::from_be_bytes(d);
        Guid(
            (u128::from(data1) << 96)
                | (u128::from(data2) << 80)
                | (u128::from(data3) << 64)
                | u128::from(data4),
        )
    }

    /// `{XXXXXXXX-XXXX-XXXX-XXXX-XXXXXXXXXXXX}` を読む (波括弧は無くてもよい。大文字小文字を問わない)。
    pub fn parse(s: &str) -> Option<Guid> {
        let s = s.trim();
        let body = match s.strip_prefix('{') {
            Some(rest) => rest.strip_suffix('}')?,
            None => s,
        };
        if body.len() != 36 {
            return None;
        }
        let mut hex = String::with_capacity(32);
        for (i, c) in body.chars().enumerate() {
            match i {
                8 | 13 | 18 | 23 => {
                    if c != '-' {
                        return None;
                    }
                }
                _ if c.is_ascii_hexdigit() => hex.push(c),
                _ => return None,
            }
        }
        u128::from_str_radix(&hex, 16).ok().map(Guid)
    }

    /// すべて 0 の GUID か。
    pub fn is_nil(&self) -> bool {
        self.0 == 0
    }
}

impl fmt::Display for Guid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let v = self.0;
        write!(
            f,
            "{{{:08X}-{:04X}-{:04X}-{:04X}-{:012X}}}",
            v >> 96,
            (v >> 80) & 0xffff,
            (v >> 64) & 0xffff,
            (v >> 48) & 0xffff,
            v & 0xffff_ffff_ffff
        )
    }
}

/// `VirtualDesktopIDs` を GUID の並びにする (16 バイトに満たない残りは捨てる)。
pub fn parse_desktop_ids(bytes: &[u8]) -> Vec<Guid> {
    bytes
        .as_chunks::<16>()
        .0
        .iter()
        .copied()
        .map(Guid::from_bytes_le)
        .collect()
}

/// desktop 1 つ。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Desktop {
    /// desktop の id。
    pub id: Guid,
    /// Task View の並びで何番目か (1 から)。
    pub number: usize,
    /// ユーザーが付けた名前。
    pub name: Option<String>,
}

impl Desktop {
    /// 見せる名前。付けた名前が無ければ「デスクトップ N」(英語は `Desktop N`)。
    pub fn label(&self, lang: Lang) -> String {
        match self.name.as_deref().map(str::trim) {
            Some(name) if !name.is_empty() => name.to_string(),
            _ => desktop_n(lang, self.number),
        }
    }
}

/// id の並びと名前の引き方から desktop の並びを作る。
pub fn desktops_from(ids: &[Guid], name_of: impl Fn(&Guid) -> Option<String>) -> Vec<Desktop> {
    ids.iter()
        .enumerate()
        .map(|(i, id)| Desktop {
            id: *id,
            number: i + 1,
            name: name_of(id),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const BYTES: [u8; 16] = [4, 3, 2, 1, 6, 5, 8, 7, 9, 10, 11, 12, 13, 14, 15, 16];

    #[test]
    fn guid_from_registry_bytes() {
        let g = Guid::from_bytes_le(BYTES);
        assert_eq!(g.0, 0x0102_0304_0506_0708_090a_0b0c_0d0e_0f10);
        assert_eq!(g.to_string(), "{01020304-0506-0708-090A-0B0C0D0E0F10}");
    }

    #[test]
    fn guid_parse_roundtrip() {
        let g = Guid::from_bytes_le(BYTES);
        assert_eq!(
            Guid::parse("{01020304-0506-0708-090A-0B0C0D0E0F10}"),
            Some(g)
        );
        assert_eq!(Guid::parse("01020304-0506-0708-090a-0b0c0d0e0f10"), Some(g));
        assert_eq!(Guid::parse("{01020304-0506-0708-090A-0B0C0D0E0F1}"), None);
        assert_eq!(Guid::parse("{01020304x0506-0708-090A-0B0C0D0E0F10}"), None);
        assert_eq!(Guid::parse("garbage"), None);
    }

    #[test]
    fn desktop_ids_split_into_chunks() {
        let mut two = BYTES.to_vec();
        two.extend([0xff; 16]);
        let ids = parse_desktop_ids(&two);
        assert_eq!(ids.len(), 2);
        assert_eq!(ids[0], Guid::from_bytes_le(BYTES));
        assert_eq!(ids[1], Guid(u128::MAX));
        two.push(1);
        assert_eq!(parse_desktop_ids(&two).len(), 2);
        assert!(parse_desktop_ids(&[]).is_empty());
    }

    #[test]
    fn label_uses_name_or_number() {
        let named = Desktop {
            id: Guid(1),
            number: 2,
            name: Some("仕事".to_string()),
        };
        assert_eq!(named.label(Lang::Ja), "仕事");
        assert_eq!(named.label(Lang::En), "仕事");
        let unnamed = Desktop {
            id: Guid(1),
            number: 2,
            name: None,
        };
        assert_eq!(unnamed.label(Lang::Ja), "デスクトップ 2");
        assert_eq!(unnamed.label(Lang::En), "Desktop 2");
        let blank = Desktop {
            id: Guid(1),
            number: 2,
            name: Some("  ".to_string()),
        };
        assert_eq!(blank.label(Lang::Ja), "デスクトップ 2");
    }

    #[test]
    fn desktops_are_numbered_in_order() {
        let ids = [Guid(10), Guid(20)];
        let ds = desktops_from(&ids, |g| (g.0 == 20).then(|| "B".to_string()));
        assert_eq!(
            ds,
            vec![
                Desktop {
                    id: Guid(10),
                    number: 1,
                    name: None
                },
                Desktop {
                    id: Guid(20),
                    number: 2,
                    name: Some("B".to_string())
                },
            ]
        );
    }
}
