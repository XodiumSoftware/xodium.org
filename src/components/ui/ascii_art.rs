//! ASCII mark for the header band.

use std::time::Duration;

use gpui::{Animation, AnimationExt, Div, ParentElement, Styled, div, px};

use crate::utils::ease_out_cubic;

/// Widest line of the mark, in characters.
pub(crate) const MARK_COLUMNS: f32 = 80.0;

/// How long one letter takes to settle.
const LETTER_ENTER_DURATION: Duration = Duration::from_millis(500);

/// Extra pause between neighbouring letters.
const LETTER_ENTER_STAGGER: Duration = Duration::from_millis(100);

/// How far a letter rises as it fades in.
const LETTER_ENTER_LIFT: f32 = 5.0;

/// The X of the Chiseled wordmark.
const CHISELED_X: &[&str] = &[r"
         ,-.--,
.--.-.  /=/, .'
\==\ -\/=/- /
 \==\ `-' ,/
  |==|,  - |
 /==/   ,   \
/==/, .--, - \
\==\- \/=/ , /
 `--`-'  `--`
"];

/// The O of the Chiseled wordmark.
const CHISELED_O: &[&str] = &[r"
    _,.---._
  ,-.' , -  `.
 /==/_,  ,  - \
|==|   .=.     |
|==|_ : ;=:  - |
|==| , '='     |
 \==\ -    ,_ /
  '.='. -   .'
    `--`--''
"];

/// The D of the Chiseled wordmark.
const CHISELED_D: &[&str] = &[r"

  _,..---._
/==/,   -  \
|==|   _   _\
|==|  .=.   |
|==|,|   | -|
|==|  '='   /
|==|-,   _`/
`-.`.____.'
"];

/// The I of the Chiseled wordmark.
const CHISELED_I: &[&str] = &[r"
   .=-.-.
  /==/_ /
 |==|, |
 |==|  |
 |==|- |
 |==| ,|
 |==|- |
 /==/. /
 `--`-`
"];

/// The U of the Chiseled wordmark.
const CHISELED_U: &[&str] = &[r"

 .--.-. .-.-.
/==/ -|/=/  /
|==| ,||=| -|
|==|- | =/  |
|==|,  \/ - |
|==|-   ,   /
/==/ , _  .'/
 `--`..---'
"];

/// The M of the Chiseled wordmark.
const CHISELED_M: &[&str] = &[r"
         ___
  .-._ .'=.'\
 /==/ \|==|  |
 |==|,|  / - |
 |==|  \/  , |
 |==|- ,   _ |
 |==| _ /\   |
 /==/  / / , /
 `--`./  `--`
"];

/// The X of the Bloody wordmark.
const BLOODY_X: &[&str] = &[r"
▒██   ██▒
▒▒ █ █ ▒░
░░  █   ░
 ░ █ █ ▒
▒██▒ ▒██▒
▒▒ ░ ░▓ ░
░░   ░▒ ░
 ░    ░
 ░    ░
"];

/// The O of the Bloody wordmark.
const BLOODY_O: &[&str] = &[r"
 ▒█████
▒██▒  ██▒
▒██░  ██▒
▒██   ██░
░ ████▓▒░
░ ▒░▒░▒░
  ░ ▒ ▒░
░ ░ ░ ▒
    ░ ░
"];

/// The D of the Bloody wordmark.
const BLOODY_D: &[&str] = &[r"
▓█████▄
▒██▀ ██▌
░██   █▌
░▓█▄   ▌
░▒████▓
 ▒▒▓  ▒
 ░ ▒  ▒
 ░ ░  ░
   ░
 ░
"];

/// The I of the Bloody wordmark.
const BLOODY_I: &[&str] = &[r"
 ██▓
▓██▒
▒██▒
░██░
░██░
░▓
 ▒ ░
 ▒ ░
 ░
"];

/// The U of the Bloody wordmark.
const BLOODY_U: &[&str] = &[r"
 █    ██
 ██  ▓██▒
▓██  ▒██░
▓▓█  ░██░
▒▒█████▓
░▒▓▒ ▒ ▒
░░▒░ ░ ░
 ░░░ ░ ░
   ░
"];

/// The M of the Bloody wordmark.
const BLOODY_M: &[&str] = &[r"
 ███▄ ▄███▓
▓██▒▀█▀ ██▒
▓██    ▓██░
▒██    ▒██
▒██▒   ░██▒
░ ▒░   ░  ░
░  ░      ░
░      ░
       ░
"];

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
    /// The Bloody font.
    Bloody,
    /// The Chiseled font.
    Chiseled,
    /// The Rebel font.
    Rebel,
    /// The Fraktur font.
    Fraktur,
}

impl AsciiArt {
    /// The X of the wordmark.
    pub(crate) fn x(self) -> &'static [&'static str] {
        match self {
            Self::Bloody => BLOODY_X,
            Self::Chiseled => CHISELED_X,
            Self::Rebel => REBEL_X,
            Self::Fraktur => FRAKTUR_X,
        }
    }

    /// The O of the wordmark.
    pub(crate) fn o(self) -> &'static [&'static str] {
        match self {
            Self::Bloody => BLOODY_O,
            Self::Chiseled => CHISELED_O,
            Self::Rebel => REBEL_O,
            Self::Fraktur => FRAKTUR_O,
        }
    }

    /// The D of the wordmark.
    pub(crate) fn d(self) -> &'static [&'static str] {
        match self {
            Self::Bloody => BLOODY_D,
            Self::Chiseled => CHISELED_D,
            Self::Rebel => REBEL_D,
            Self::Fraktur => FRAKTUR_D,
        }
    }

    /// The I of the wordmark.
    pub(crate) fn i(self) -> &'static [&'static str] {
        match self {
            Self::Bloody => BLOODY_I,
            Self::Chiseled => CHISELED_I,
            Self::Rebel => REBEL_I,
            Self::Fraktur => FRAKTUR_I,
        }
    }

    /// The U of the wordmark.
    pub(crate) fn u(self) -> &'static [&'static str] {
        match self {
            Self::Bloody => BLOODY_U,
            Self::Chiseled => CHISELED_U,
            Self::Rebel => REBEL_U,
            Self::Fraktur => FRAKTUR_U,
        }
    }

    /// The M of the wordmark.
    pub(crate) fn m(self) -> &'static [&'static str] {
        match self {
            Self::Bloody => BLOODY_M,
            Self::Chiseled => CHISELED_M,
            Self::Rebel => REBEL_M,
            Self::Fraktur => FRAKTUR_M,
        }
    }

    /// The wordmark's letters, in reading order.
    pub(crate) fn letters(self) -> [&'static [&'static str]; 6] {
        [self.x(), self.o(), self.d(), self.i(), self.u(), self.m()]
    }

    /// The widest line of the font's wordmark, in columns.
    pub(crate) fn columns(self) -> usize {
        self.letters()
            .into_iter()
            .map(|letter| {
                merge(letter)
                    .split('\n')
                    .map(|line| line.chars().count())
                    .max()
                    .unwrap_or(0)
            })
            .sum()
    }
}

/// The XODIUM lettering as an ASCII block.
pub(crate) fn ascii_art(font: AsciiArt, font_index: usize) -> Div {
    div().flex().children(
        font.letters()
            .into_iter()
            .enumerate()
            .map(|(index, letter)| {
                let delay =
                    LETTER_ENTER_STAGGER.saturating_mul(u32::try_from(index).unwrap_or(u32::MAX));
                let total = delay + LETTER_ENTER_DURATION;
                let hold = delay.as_secs_f32() / total.as_secs_f32();
                let id = format!("header-mark-letter-{font_index}-{index}");

                div().flex_shrink_0().child(merge(letter)).with_animation(
                    id,
                    Animation::new(total).with_easing(move |progress| {
                        ease_out_cubic((progress - hold) / (1.0 - hold))
                    }),
                    |letter, progress| {
                        letter
                            .relative()
                            .top(px(LETTER_ENTER_LIFT * (1.0 - progress)))
                            .opacity(progress)
                    },
                )
            }),
    )
}
