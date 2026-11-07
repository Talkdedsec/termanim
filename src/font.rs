use crate::{Canvas, Rgb};

/// 3x5 block font, rows separated by spaces.
const FONT: &[(char, &str)] = &[
    ('0', "### #.# #.# #.# ###"),
    ('1', ".#. ##. .#. .#. ###"),
    ('2', "### ..# ### #.. ###"),
    ('3', "### ..# ### ..# ###"),
    ('4', "#.# #.# ### ..# ..#"),
    ('5', "### #.. ### ..# ###"),
    ('6', "### #.. ### #.# ###"),
    ('7', "### ..# ..# ..# ..#"),
    ('8', "### #.# ### #.# ###"),
    ('9', "### #.# ### ..# ###"),
    ('A', ".#. #.# ### #.# #.#"),
    ('B', "##. #.# ##. #.# ##."),
    ('C', "### #.. #.. #.. ###"),
    ('D', "##. #.# #.# #.# ##."),
    ('E', "### #.. ### #.. ###"),
    ('F', "### #.. ### #.. #.."),
    ('G', "### #.. #.# #.# ###"),
    ('H', "#.# #.# ### #.# #.#"),
    ('I', "### .#. .#. .#. ###"),
    ('J', "..# ..# ..# #.# ###"),
    ('K', "#.# #.# ##. #.# #.#"),
    ('L', "#.. #.. #.. #.. ###"),
    ('M', "#.# ### ### #.# #.#"),
    ('N', "##. #.# #.# #.# #.#"),
    ('O', "### #.# #.# #.# ###"),
    ('P', "### #.# ### #.. #.."),
    ('Q', "### #.# #.# ### ..#"),
    ('R', "##. #.# ##. #.# #.#"),
    ('S', "### #.. ### ..# ###"),
    ('T', "### .#. .#. .#. .#."),
    ('U', "#.# #.# #.# #.# ###"),
    ('V', "#.# #.# #.# #.# .#."),
    ('W', "#.# #.# ### ### #.#"),
    ('X', "#.# #.# .#. #.# #.#"),
    ('Y', "#.# #.# .#. .#. .#."),
    ('Z', "### ..# .#. #.. ###"),
    (':', "... .#. ... .#. ..."),
    ('.', "... ... ... ... .#."),
    ('!', ".#. .#. .#. ... .#."),
    ('?', "### ..# .## ... .#."),
    ('-', "... ... ### ... ..."),
    ('+', "... .#. ### .#. ..."),
    ('/', "..# ..# .#. #.. #.."),
    ('%', "#.# ..# .#. #.. #.#"),
];

const EMPTY: &str = "... ... ... ... ...";

/// Cells one letter takes horizontally: 3 pixels, 2 cells each, plus a 2-cell gap.
pub const ADVANCE: i32 = 8;

fn glyph(ch: char) -> &'static str {
    let ch = match ch {
        'ç' | 'Ç' => 'C',
        'ş' | 'Ş' => 'S',
        'ğ' | 'Ğ' => 'G',
        'ü' | 'Ü' => 'U',
        'ö' | 'Ö' => 'O',
        'ı' | 'İ' => 'I',
        c => c.to_ascii_uppercase(),
    };
    FONT.iter().find(|g| g.0 == ch).map_or(EMPTY, |g| g.1)
}

pub fn big_width(s: &str) -> i32 {
    (s.chars().count() as i32 * ADVANCE - 2).max(0)
}

/// Lit cells of `s` in the big font, relative to its top-left, tagged with the letter index.
pub fn big_pixels(s: &str) -> Vec<(usize, i32, i32)> {
    let mut v = vec![];
    for (i, ch) in s.chars().enumerate() {
        for (row, bits) in glyph(ch).split(' ').enumerate() {
            for (col, b) in bits.chars().enumerate() {
                if b == '#' {
                    let x = i as i32 * ADVANCE + col as i32 * 2;
                    v.push((i, x, row as i32));
                    v.push((i, x + 1, row as i32));
                }
            }
        }
    }
    v
}

/// Draws `s` five rows tall at `(x, y)`. `col(letter, cell_x, cell_y)` colours each
/// cell; returning `None` leaves it out.
pub fn big_text(c: &mut Canvas, x: i32, y: i32, s: &str, ch: char, mut col: impl FnMut(usize, i32, i32) -> Option<Rgb>) {
    for (i, px, py) in big_pixels(s) {
        let (cx, cy) = (x + px, y + py);
        if let Some(fg) = col(i, cx, cy) {
            c.set(cx, cy, ch, fg);
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn glyphs_are_3x5() {
        for (ch, g) in super::FONT {
            let rows: Vec<&str> = g.split(' ').collect();
            assert_eq!(rows.len(), 5, "{ch}");
            assert!(rows.iter().all(|r| r.len() == 3 && r.chars().all(|b| b == '#' || b == '.')), "{ch}");
        }
    }
}
