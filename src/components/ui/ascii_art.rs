//! ASCII mark for the header band.

use std::sync::LazyLock;
use std::time::Duration;

use gpui::{Div, ParentElement, SharedString, Styled, div, px};

use crate::motion::ease_out_cubic;

/// Widest line of the mark, in characters.
pub(crate) const MARK_COLUMNS: f32 = 80.0;

/// How long one letter takes to settle.
const LETTER_ENTER_DURATION: Duration = Duration::from_millis(900);

/// Extra pause between neighbouring letters.
const LETTER_ENTER_STAGGER: Duration = Duration::from_millis(180);

/// How far a letter rises as it fades in.
const LETTER_ENTER_LIFT: f32 = 5.0;

/// How long the staggered letter reveal takes.
pub(crate) fn reveal_duration() -> Duration {
    LETTER_ENTER_DURATION + LETTER_ENTER_STAGGER * 5
}

/// The X of the Rebel wordmark.
const REBEL_X: &[&str] = &[r"
 █████ █████
▒▒███ ▒▒███
 ▒▒███ ███
  ▒▒█████
   ███▒███
  ███ ▒▒███
 █████ █████
▒▒▒▒▒ ▒▒▒▒▒
"];

/// The O of the Rebel wordmark.
const REBEL_O: &[&str] = &[r"
    ███████
  ███▒▒▒▒▒███
 ███     ▒▒███
▒███      ▒███
▒███      ▒███
▒▒███     ███
 ▒▒▒███████▒
   ▒▒▒▒▒▒▒
"];

/// The D of the Rebel wordmark.
const REBEL_D: &[&str] = &[r"
 ██████████
▒▒███▒▒▒▒███
 ▒███   ▒▒███
 ▒███    ▒███
 ▒███    ▒███
 ▒███    ███
 ██████████
▒▒▒▒▒▒▒▒▒▒
"];

/// The I of the Rebel wordmark.
const REBEL_I: &[&str] = &[r"
 █████
▒▒███
 ▒███
 ▒███
 ▒███
 ▒███
 █████
▒▒▒▒▒
"];

/// The U of the Rebel wordmark.
const REBEL_U: &[&str] = &[r"
 █████  █████
▒▒███  ▒▒███
 ▒███   ▒███
 ▒███   ▒███
 ▒███   ▒███
 ▒███   ▒███
 ▒▒████████
  ▒▒▒▒▒▒▒▒
"];

/// The M of the Rebel wordmark.
const REBEL_M: &[&str] = &[r"
 ██████   ██████
▒▒██████ ██████
 ▒███▒█████▒███
 ▒███▒▒███ ▒███
 ▒███ ▒▒▒  ▒███
 ▒███      ▒███
 █████     █████
▒▒▒▒▒     ▒▒▒▒▒
"];

/// The X of the Fraktur wordmark.
const FRAKTUR_X: &[&str] = &[r#"             ..
   .H88x.  :~)88:
  x888888X ~:8888
 ~   "8888X  %88"
      X8888
   .xxX8888xxxd>
  :88888888888"
  ~   '8888
 xx.  X8888:    .
X888  X88888x.x"
X88% : '%8888"
 "*=~    `""#];

/// The O of the Fraktur wordmark.
const FRAKTUR_O: &[&str] = &[r#"        ....
    .x~X88888Hx.
   H8X 888888888h.
  8888:`*888888888:
  88888:        `%8
. `88888          ?>
`. ?888%           X
  ~*??.            >
 .x88888h.        <
:"""8888888x..  .x
`    `*888888888"
        ""***""#];

/// The D of the Fraktur wordmark.
const FRAKTUR_D: &[&str] = &[r#"       ....
   .xH888888Hx.
 .H8888888888888:
 888*"""?""*88888X
'f     d8x.   ^%88k
'>    <88888X   '?8
 `:..:`888888>    8>
        `"*88     X
   .xHHhx.."      !
  X88888888hx. ..!
 !   "*888888888"
        ^"***"`"#];

/// The I of the Fraktur wordmark.
const FRAKTUR_I: &[&str] = &[r#"    .....     .
  .d88888Neu. 'L
  F""""*8888888F
 *      `"*88*"
  -....    ue=:.
         :88N  `
         9888L
  uzu.   `8888L
,""888i   ?8888
4  9888L   %888>
'  '8888   '88%
     "*8Nu.z*""#];

/// The U of the Fraktur wordmark.
const FRAKTUR_U: &[&str] = &[r#"
  x8h.     x8.
:88888> .x8888x.
 `8888   `8888f
  8888    8888'
  8888    8888
  8888    8888
  8888    8888
  8888    8888
-n88888x>"88888x-
  `%888"  4888!`
    `"      ""#];

/// The M of the Fraktur wordmark.
const FRAKTUR_M: &[&str] = &[r#"    ...     ..      ..
  x*8888x.:*8888: -"888:
 X   48888X `8888H  8888
X8x.  8888X  8888X  !888>
X8888 X8888  88888   "*8%-
'*888!X8888> X8888  xH8>
  `?8 `8888  X888X X888>
  -^  '888"  X888  8888>
   dx '88~x. !88~  8888>
 .8888Xf.888x:!    X888X.:
:""888":~"888"     `888*"
    "~'    "~        ""#];

/// The lowercase x of the Fraktur wordmark.
const FRAKTUR_LOWER_X: &[&str] = &[r#"

   uL   ..
 .@88b  @88R
'"Y888k/"*P
   Y888L
    8888
    `888N
 .u./"888&
d888" Y888*"
` "Y   Y"
"#];

/// The lowercase o of the Fraktur wordmark.
const FRAKTUR_LOWER_O: &[&str] = &[r#"

       u.
 ...ue888b
 888R Y888r
 888R I888>
 888R I888>
 888R I888>
u8888cJ888
 "*888*P"
   'Y"
"#];

/// The lowercase d of the Fraktur wordmark.
const FRAKTUR_LOWER_D: &[&str] = &[r#"   ..
 dF
'88bu.
'*88888bu
  ^"*8888N
 beWE "888L
 888E  888E
 888E  888E
 888E  888F
.888N..888
 `"888*""
    """#];

/// The lowercase i of the Fraktur wordmark.
const FRAKTUR_LOWER_I: &[&str] = &[r#"   .
  @88>
  %8P
   .
 .@88u
''888E`
  888E
  888E
  888E
  888&
  R888"
   """#];

/// The lowercase u of the Fraktur wordmark.
const FRAKTUR_LOWER_U: &[&str] = &[r#"

   x.    .
 .@88k  z88u
~"8888 ^8888
  8888  888R
  8888  888R
  8888  888R
  8888 ,888B .
 "8888Y 8888"
  `Y"   'YP
"#];

/// The lowercase m of the Fraktur wordmark.
const FRAKTUR_LOWER_M: &[&str] = &[r#"

   ..    .     :
 .888: x888  x888.
~`8888~'888X`?888f`
  X888  888X '888>
  X888  888X '888>
  X888  888X '888>
  X888  888X '888>
 "*88%""*88" '888!`
   `~    "    `"`
"#];

/// The X of the Larry 3D wordmark.
const LARRY_3D_X: &[&str] = &[r"
 __   __
/\ \ /\ \
\ `\`\/'/'
 `\/ > <
    \/'/\`\
    /\_\\ \_\
    \/_/ \/_/


"];

/// The O of the Larry 3D wordmark.
const LARRY_3D_O: &[&str] = &[r"
 _____
/\  __`\
\ \ \/\ \
 \ \ \ \ \
  \ \ \_\ \
   \ \_____\
    \/_____/


"];

/// The D of the Larry 3D wordmark.
const LARRY_3D_D: &[&str] = &[r"
 ____
/\  _`\
\ \ \/\ \
 \ \ \ \ \
  \ \ \_\ \
   \ \____/
    \/___/


"];

/// The I of the Larry 3D wordmark.
const LARRY_3D_I: &[&str] = &[r"
 ______
/\__  _\
\/_/\ \/
   \ \ \
    \_\ \__
    /\_____\
    \/_____/


"];

/// The U of the Larry 3D wordmark.
const LARRY_3D_U: &[&str] = &[r"
 __  __
/\ \/\ \
\ \ \ \ \
 \ \ \ \ \
  \ \ \_\ \
   \ \_____\
    \/_____/


"];

/// The M of the Larry 3D wordmark.
const LARRY_3D_M: &[&str] = &[r"

 /'\_/`\
/\      \
\ \ \__\ \
 \ \ \_/\ \
  \ \_\\ \_\
   \/_/ \/_/


"];

/// Layers ASCII art blocks, with later blocks winning on overlap.
fn merge(parts: &[&str]) -> String {
    let mut lines: Vec<Vec<char>> = Vec::new();

    for part in parts {
        for (row, line) in part.split('\n').enumerate() {
            if lines.len() == row {
                lines.push(Vec::new());
            }

            let merged = &mut lines[row];
            let width = line.chars().count();
            merged.resize(merged.len().max(width), ' ');

            for (column, character) in line.chars().enumerate() {
                if character != ' ' {
                    merged[column] = character;
                }
            }
        }
    }

    let mut output = String::new();
    for (index, line) in lines.into_iter().enumerate() {
        if index > 0 {
            output.push('\n');
        }
        output.extend(line);
    }
    output
}

/// An ASCII art font.
#[derive(Clone, Copy)]
pub(crate) enum AsciiArt {
    /// The Rebel font.
    Rebel,
    /// The Fraktur font.
    Fraktur,
    /// The lowercase Fraktur font.
    FrakturLower,
    /// The Larry 3D font.
    Larry3d,
}

impl AsciiArt {
    /// The X of the wordmark.
    pub(crate) fn x(self) -> &'static [&'static str] {
        match self {
            Self::Rebel => REBEL_X,
            Self::Fraktur => FRAKTUR_X,
            Self::FrakturLower => FRAKTUR_LOWER_X,
            Self::Larry3d => LARRY_3D_X,
        }
    }

    /// The O of the wordmark.
    pub(crate) fn o(self) -> &'static [&'static str] {
        match self {
            Self::Rebel => REBEL_O,
            Self::Fraktur => FRAKTUR_O,
            Self::FrakturLower => FRAKTUR_LOWER_O,
            Self::Larry3d => LARRY_3D_O,
        }
    }

    /// The D of the wordmark.
    pub(crate) fn d(self) -> &'static [&'static str] {
        match self {
            Self::Rebel => REBEL_D,
            Self::Fraktur => FRAKTUR_D,
            Self::FrakturLower => FRAKTUR_LOWER_D,
            Self::Larry3d => LARRY_3D_D,
        }
    }

    /// The I of the wordmark.
    pub(crate) fn i(self) -> &'static [&'static str] {
        match self {
            Self::Rebel => REBEL_I,
            Self::Fraktur => FRAKTUR_I,
            Self::FrakturLower => FRAKTUR_LOWER_I,
            Self::Larry3d => LARRY_3D_I,
        }
    }

    /// The U of the wordmark.
    pub(crate) fn u(self) -> &'static [&'static str] {
        match self {
            Self::Rebel => REBEL_U,
            Self::Fraktur => FRAKTUR_U,
            Self::FrakturLower => FRAKTUR_LOWER_U,
            Self::Larry3d => LARRY_3D_U,
        }
    }

    /// The M of the wordmark.
    pub(crate) fn m(self) -> &'static [&'static str] {
        match self {
            Self::Rebel => REBEL_M,
            Self::Fraktur => FRAKTUR_M,
            Self::FrakturLower => FRAKTUR_LOWER_M,
            Self::Larry3d => LARRY_3D_M,
        }
    }

    /// The wordmark's letters, in reading order.
    pub(crate) fn letters(self) -> [&'static [&'static str]; 6] {
        [self.x(), self.o(), self.d(), self.i(), self.u(), self.m()]
    }

    /// The font's position in the cached wordmarks.
    fn index(self) -> usize {
        match self {
            Self::Rebel => 0,
            Self::Fraktur => 1,
            Self::FrakturLower => 2,
            Self::Larry3d => 3,
        }
    }

    /// The font's merged wordmark.
    fn wordmark(self) -> &'static CachedWordmark {
        &WORDMARKS[self.index()]
    }

    /// The widest line of the font's wordmark, in columns.
    pub(crate) fn columns(self) -> usize {
        self.wordmark().columns
    }
}

/// A font's merged wordmark and its widest line.
struct CachedWordmark {
    /// Merged letters, in reading order.
    letters: [SharedString; 6],
    /// Widest line of the merged wordmark, in columns.
    columns: usize,
}

impl CachedWordmark {
    /// Merges a font's letters and measures the widest line.
    fn new(font: AsciiArt) -> Self {
        let letters = font
            .letters()
            .map(|letter| SharedString::from(merge(letter)));
        let columns = letters
            .iter()
            .map(|letter| {
                letter
                    .split('\n')
                    .map(|line| line.chars().count())
                    .max()
                    .unwrap_or(0)
            })
            .sum();

        Self { letters, columns }
    }
}

/// Merged wordmark lettering, cached per font.
static WORDMARKS: LazyLock<[CachedWordmark; 4]> = LazyLock::new(|| {
    [
        AsciiArt::Rebel,
        AsciiArt::Fraktur,
        AsciiArt::FrakturLower,
        AsciiArt::Larry3d,
    ]
    .map(CachedWordmark::new)
});

/// The XODIUM lettering as an ASCII block.
pub(crate) fn ascii_art(font: AsciiArt, elapsed: Duration) -> Div {
    div().flex().children(
        font.wordmark()
            .letters
            .iter()
            .enumerate()
            .map(|(index, letter)| {
                let delay =
                    LETTER_ENTER_STAGGER.saturating_mul(u32::try_from(index).unwrap_or(u32::MAX));
                let progress = if elapsed > delay {
                    let fraction = elapsed.saturating_sub(delay).as_secs_f32()
                        / LETTER_ENTER_DURATION.as_secs_f32();
                    ease_out_cubic(fraction)
                } else {
                    0.0
                };

                div()
                    .flex_shrink_0()
                    .child(letter.clone())
                    .relative()
                    .top(px(LETTER_ENTER_LIFT * (1.0 - progress)))
                    .opacity(progress)
            }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use wasm_bindgen_test::wasm_bindgen_test;

    #[wasm_bindgen_test]
    fn merge_ignores_empty_input() {
        assert_eq!(merge(&[]), "");
        assert_eq!(merge(&["", ""]), "");
    }

    #[wasm_bindgen_test]
    fn merge_lets_later_blocks_win() {
        assert_eq!(merge(&["ab", "cd"]), "cd");
        assert_eq!(merge(&["ab", " c"]), "ac");
        assert_eq!(merge(&["ab", "  "]), "ab");
    }

    #[wasm_bindgen_test]
    fn merge_keeps_uneven_rows_and_wide_characters() {
        assert_eq!(merge(&["a\nbc"]), "a\nbc");
        assert_eq!(merge(&["█▒", "▒█"]), "▒█");
    }

    #[wasm_bindgen_test]
    fn columns_match_the_merged_letters() {
        for (index, font) in [
            AsciiArt::Rebel,
            AsciiArt::Fraktur,
            AsciiArt::FrakturLower,
            AsciiArt::Larry3d,
        ]
        .into_iter()
        .enumerate()
        {
            let expected: usize = font
                .letters()
                .into_iter()
                .map(|letter| {
                    merge(letter)
                        .split('\n')
                        .map(|line| line.chars().count())
                        .max()
                        .unwrap_or(0)
                })
                .sum();

            assert!(expected > 0, "font {index} has no width");
            assert_eq!(font.columns(), expected, "font {index}");
            assert_eq!(font.columns(), expected, "font {index} is stable");
        }
    }
}
