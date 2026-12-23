//! Binary files: a hex dump in the style of `xxd`, and a text view in which
//! everything that is not printable text is shown as a visible code.
//!
//! Both views color bytes by kind (NUL, printable, whitespace, control, and
//! non-ASCII), with the same colors, so the two are easy to compare.

use unicode_width::UnicodeWidthChar;

use super::plain;
use crate::style::{Color, Line, Style};

/// Bytes shown on each line of the dump, as in `xxd`.
pub const BYTES_PER_LINE: usize = 16;
/// Bytes in each group of hex digits, as in `xxd`.
const GROUP: usize = 2;

/// What a byte is, for coloring.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Null,
    Printable,
    Whitespace,
    Control,
    NonAscii,
}

fn kind(byte: u8) -> Kind {
    match byte {
        0 => Kind::Null,
        b'\t' | b'\n' | b'\r' | 0x0b | 0x0c | b' ' => Kind::Whitespace,
        0x21..=0x7e => Kind::Printable,
        0x01..=0x1f | 0x7f => Kind::Control,
        _ => Kind::NonAscii,
    }
}

fn style(kind: Kind) -> Style {
    let fg = |n| Style {
        fg: Some(Color::Ansi(n)),
        ..Style::default()
    };
    match kind {
        Kind::Null => Style {
            dim: true,
            ..Style::default()
        },
        Kind::Printable => fg(6),
        Kind::Whitespace => fg(2),
        Kind::Control => fg(5),
        Kind::NonAscii => fg(3),
    }
}

/// The style of the offset column.
fn offset_style() -> Style {
    Style {
        dim: true,
        ..Style::default()
    }
}

/// A dump of `bytes`, one line per 16 bytes, as `xxd` prints it:
/// `00000010: 0201 0100 0000 0000 0000 0000 0000 0000  ................`
pub fn dump(bytes: &[u8]) -> Vec<Line> {
    // Eight digits, as in xxd, or more for files of 4 GiB and up.
    let digits = format!("{:x}", bytes.len().saturating_sub(1)).len().max(8);
    bytes
        .chunks(BYTES_PER_LINE)
        .enumerate()
        .map(|(row, chunk)| dump_line(row * BYTES_PER_LINE, chunk, digits))
        .collect()
}

fn dump_line(offset: usize, chunk: &[u8], digits: usize) -> Line {
    let mut line = Line::default();
    line.push(&format!("{offset:0digits$x}:"), offset_style());
    for (i, &byte) in chunk.iter().enumerate() {
        if i % GROUP == 0 {
            line.push(" ", Style::default());
        }
        line.push(&format!("{byte:02x}"), style(kind(byte)));
    }
    // Pad a short last line so its text column lines up with the others.
    let missing = BYTES_PER_LINE - chunk.len();
    let groups = BYTES_PER_LINE / GROUP - chunk.len().div_ceil(GROUP);
    line.push(&" ".repeat(missing * 2 + groups), Style::default());
    line.push("  ", Style::default());
    for &byte in chunk {
        let k = kind(byte);
        let c = if k == Kind::Printable || byte == b' ' {
            byte as char
        } else {
            '.'
        };
        line.push(c.encode_utf8(&mut [0; 4]), style(k));
    }
    line
}

/// The dump line that shows byte `offset`.
pub fn row_of_offset(offset: usize) -> usize {
    offset / BYTES_PER_LINE
}

/// The text view of a binary file: lines split at `\n`, with tabs expanded and
/// everything that could disturb the terminal or is invisible shown as a code:
/// control characters in caret notation (`^@`, `^[`), bytes that are not
/// UTF-8 as `<ff>`, and invisible or unusual characters as `<U+202E>`.
pub fn text(bytes: &[u8]) -> Vec<Line> {
    let mut lines: Vec<Line> = bytes.split(|&b| b == b'\n').map(text_line).collect();
    // A final newline ends the last line rather than starting another, as in `str::lines`.
    if bytes.is_empty() || bytes.ends_with(b"\n") {
        lines.pop();
    }
    lines
}

fn text_line(bytes: &[u8]) -> Line {
    let tab = plain::tab_width();
    let mut line = Line::default();
    let mut col = 0;
    let code = |line: &mut Line, col: &mut usize, text: &str, kind: Kind| {
        line.push(text, style(kind));
        *col += text.len();
    };
    for chunk in bytes.utf8_chunks() {
        for c in chunk.valid().chars() {
            match c {
                '\t' => {
                    let spaces = tab - (col % tab);
                    line.push(&" ".repeat(spaces), Style::default());
                    col += spaces;
                }
                '\0' => code(&mut line, &mut col, "^@", Kind::Null),
                c if (c as u32) < 0x20 || c == '\x7f' => {
                    let caret = format!("^{}", char::from(c as u8 ^ 0x40));
                    code(&mut line, &mut col, &caret, Kind::Control);
                }
                c if !shows_as_text(c) => {
                    let name = format!("<U+{:04X}>", c as u32);
                    code(&mut line, &mut col, &name, Kind::Control);
                }
                c => {
                    line.push(c.encode_utf8(&mut [0; 4]), Style::default());
                    col += c.width().unwrap_or(0);
                }
            }
        }
        for byte in chunk.invalid() {
            code(
                &mut line,
                &mut col,
                &format!("<{byte:02x}>"),
                Kind::NonAscii,
            );
        }
    }
    line
}

/// Whether `c` can be shown as itself: not a control character, and not one of
/// the characters that are invisible or change how other text is shown
/// (formatting and direction marks, line separators, private use characters,
/// and noncharacters).
fn shows_as_text(c: char) -> bool {
    let n = c as u32;
    !(c.is_control()
        || matches!(n,
            0xad
            | 0x600..=0x605
            | 0x61c
            | 0x6dd
            | 0x70f
            | 0x180e
            | 0x200b..=0x200c
            | 0x200e..=0x200f
            | 0x2028..=0x202e
            | 0x2060..=0x206f
            | 0xfdd0..=0xfdef
            | 0xfeff
            | 0xfff9..=0xfffb
            | 0xe000..=0xf8ff
            | 0xe0000..=0xe0fff
            | 0xf0000..)
        || n & 0xfffe == 0xfffe)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::markup;

    fn texts(lines: &[Line]) -> Vec<String> {
        lines.iter().map(Line::text).collect()
    }

    #[test]
    fn dump_looks_like_xxd() {
        let bytes: Vec<u8> = (0u8..20).chain(*b"Hi there").collect();
        assert_eq!(
            texts(&dump(&bytes)),
            vec![
                "00000000: 0001 0203 0405 0607 0809 0a0b 0c0d 0e0f  ................",
                "00000010: 1011 1213 4869 2074 6865 7265            ....Hi there",
            ]
        );
    }

    #[test]
    fn odd_last_line_lines_up() {
        let lines = texts(&dump(b"abc"));
        assert_eq!(
            lines,
            vec!["00000000: 6162 63                                  abc"]
        );
        assert_eq!(
            lines[0].find("abc"),
            texts(&dump(&[b'a'; 16]))[0].find("aaa")
        );
    }

    #[test]
    fn empty_input_has_no_lines() {
        assert!(dump(b"").is_empty());
        assert!(text(b"").is_empty());
    }

    #[test]
    fn long_files_get_wider_offsets() {
        let digits = |len: usize| format!("{:x}", len.saturating_sub(1)).len().max(8);
        assert_eq!(digits(16), 8);
        assert_eq!(digits(1 << 32), 8);
        assert_eq!(digits((1 << 32) + 1), 9);
        assert!(
            dump_line(1 << 32, b"a", 9)
                .text()
                .starts_with("100000000: 61")
        );
    }

    #[test]
    fn bytes_are_colored_by_kind() {
        let line = &dump(b"\0A \x01\xff")[0];
        let pad = " ".repeat(29);
        assert_eq!(
            markup(line),
            format!(
                "{{dim}}00000000:{{/}} {{dim}}00{{/}}{{fg6}}41{{/}} {{fg2}}20{{/}}{{fg5}}01{{/}} \
                 {{fg3}}ff{{/}}{pad}{{dim}}.{{/}}{{fg6}}A{{/}}{{fg2}} {{/}}{{fg5}}.{{/}}{{fg3}}.{{/}}"
            )
        );
    }

    #[test]
    fn text_view_shows_codes() {
        let lines = text(b"a\0b\x1b[1m\tc\xff\xfed\r\nnext\n");
        assert_eq!(texts(&lines), vec!["a^@b^[[1m       c<ff><fe>d^M", "next"]);
        assert_eq!(
            markup(&lines[0]),
            "a{dim}^@{/}b{fg5}^[{/}[1m       c{fg3}<ff><fe>{/}d{fg5}^M{/}"
        );
    }

    #[test]
    fn text_view_shows_invisible_characters() {
        let lines = text("ab\u{202e}cd\u{200b}\u{feff}\u{85}é👍🏽\u{200d}x".as_bytes());
        assert_eq!(
            texts(&lines),
            vec!["ab<U+202E>cd<U+200B><U+FEFF><U+0085>é👍🏽\u{200d}x"]
        );
    }

    #[test]
    fn text_lines_match_newlines() {
        assert_eq!(text(b"a\nb").len(), 2);
        assert_eq!(text(b"a\nb\n").len(), 2);
        assert_eq!(text(b"\n\n").len(), 2);
    }
}
