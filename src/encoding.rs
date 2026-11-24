//! Text encoding, decoding, and Russian transliteration.
//!
//! Available with the `encoding` Cargo feature.

use std::borrow::Cow;

/// Selects the encoding or transliteration used by [`EncodeExt`] and [`DecodeExt`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Encoding {
    /// Unicode UTF-8.
    Utf8,
    /// IBM code page 866 (DOS Cyrillic).
    Cp866,
    /// Windows code page 1251 (Windows Cyrillic).
    Cp1251,
    /// Simplified Russian transliteration into ASCII, based on GOST R 7.0.34-2014.
    ///
    /// In all-uppercase Russian words, every letter of a multiletter mapping is
    /// uppercase. The hard and soft signs are dropped. Decoding interprets the
    /// bytes as UTF-8 and returns the resulting text as-is.
    ///
    /// Additional symbol mappings
    ///
    /// | Input | ASCII output |
    /// | --- | --- |
    /// | No-break space (`U+00A0`) | Space (`U+0020`) |
    /// | Degree sign (`°`) | `o` |
    /// | Horizontal ellipsis (`…`) | `...` |
    /// | Degree Celsius (`℃`) | `oC` |
    /// | Numero sign (`№`) | `#` |
    /// | En dash (`–`) and em dash (`—`) | `-` |
    /// | Guillemets (`«`, `»`) and curly double quotes (`“`, `”`) | `"` |
    TranslitRu,
}

/// Extension methods for encoding a UTF-8 string as bytes.
pub trait EncodeExt {
    /// Encodes the string, replacing each unrepresentable character with `b'?'`.
    #[must_use]
    fn encode(&self, encoding: Encoding) -> Cow<'_, [u8]>;

    /// Encodes the string, inserting `repl_char` as a raw byte for each
    /// unrepresentable character.
    ///
    /// UTF-8 encoding and ASCII input return the original bytes as a borrowed slice.
    /// Choose an ASCII replacement byte to keep [`Encoding::TranslitRu`] output ASCII.
    #[must_use]
    fn encode_with_repl(&self, encoding: Encoding, repl_char: u8) -> Cow<'_, [u8]>;
}

/// Extension methods for decoding a byte slice into a UTF-8 string.
pub trait DecodeExt {
    /// Decodes the bytes using `encoding`, replacing malformed sequences with
    /// `U+FFFD`.
    ///
    /// With [`Encoding::Utf8`] or [`Encoding::TranslitRu`], decoding preserves
    /// a leading UTF-8 BOM as `U+FEFF` and borrows the input if it is valid UTF-8.
    #[must_use]
    fn decode(&self, encoding: Encoding) -> Cow<'_, str>;
}

impl EncodeExt for str {
    #[inline]
    fn encode(&self, encoding: Encoding) -> Cow<'_, [u8]> {
        self.encode_with_repl(encoding, b'?')
    }

    #[inline]
    fn encode_with_repl(&self, encoding: Encoding, repl_char: u8) -> Cow<'_, [u8]> {
        match encoding {
            Encoding::Utf8 => encode_with_repl(self, encoding_rs::UTF_8, repl_char),
            Encoding::Cp866 => encode_with_repl(self, encoding_rs::IBM866, repl_char),
            Encoding::Cp1251 => encode_with_repl(self, encoding_rs::WINDOWS_1251, repl_char),
            Encoding::TranslitRu => encode_translit_ru_with_repl(self, repl_char),
        }
    }
}

impl DecodeExt for [u8] {
    #[inline]
    fn decode(&self, encoding: Encoding) -> Cow<'_, str> {
        match encoding {
            // TranslitRu decoding is not supported, fallback to UTF-8
            Encoding::Utf8 | Encoding::TranslitRu => {
                encoding_rs::UTF_8.decode_without_bom_handling(self).0
            }
            Encoding::Cp866 => encoding_rs::IBM866.decode_without_bom_handling(self).0,
            Encoding::Cp1251 => {
                encoding_rs::WINDOWS_1251
                    .decode_without_bom_handling(self)
                    .0
            }
        }
    }
}

fn encode_with_repl<'a>(
    input: &'a str,
    encoding: &'static encoding_rs::Encoding,
    repl_char: u8,
) -> Cow<'a, [u8]> {
    if encoding == encoding_rs::UTF_8 || input.is_ascii() {
        return Cow::Borrowed(input.as_bytes());
    }

    // Single-byte encodings use at most one output byte per UTF-8 byte,
    // including replacements. Initialize the buffer once for all encoder calls.
    let mut output: Vec<u8> = vec![0; input.len()];

    let mut encoder = encoding.new_encoder();
    let mut total_read: usize = 0;
    let mut total_written: usize = 0;

    loop {
        let (result, read, written) = encoder.encode_from_utf8_without_replacement(
            &input[total_read..],
            &mut output[total_written..],
            true,
        );
        total_read += read;
        total_written += written;
        match result {
            encoding_rs::EncoderResult::OutputFull => unreachable!(),
            encoding_rs::EncoderResult::Unmappable(_) => {
                output[total_written] = repl_char;
                total_written += 1;
            }
            encoding_rs::EncoderResult::InputEmpty => {
                output.truncate(total_written);
                return Cow::Owned(output);
            }
        }
    }
}

fn chars_with_russian_word_case(input: &str) -> impl Iterator<Item = (char, bool)> {
    input
        .split_inclusive(|ch| !matches!(ch, 'А'..='я' | 'Ё' | 'ё'))
        .flat_map(|word| {
            let uppercase_word = !word.contains(|ch| matches!(ch, 'а'..='я' | 'ё'));
            word.chars().map(move |ch| (ch, uppercase_word))
        })
}

fn encode_translit_ru_with_repl(input: &str, repl_char: u8) -> Cow<'_, [u8]> {
    if input.is_ascii() {
        return Cow::Borrowed(input.as_bytes());
    }

    let mut output: Vec<u8> = Vec::with_capacity(input.len() + input.len() / 3);

    for (ch, uppercase_word) in chars_with_russian_word_case(input) {
        #[allow(clippy::match_same_arms)]
        let mapped: &[u8] = match ch {
            // Letters (GOST R 7.0.34-2014)
            'а' => b"a",
            'б' => b"b",
            'в' => b"v",
            'г' => b"g",
            'д' => b"d",
            'е' => b"e",
            'ё' => b"yo",
            'ж' => b"zh",
            'з' => b"z",
            'и' => b"i",
            'й' => b"j",
            'к' => b"k",
            'л' => b"l",
            'м' => b"m",
            'н' => b"n",
            'о' => b"o",
            'п' => b"p",
            'р' => b"r",
            'с' => b"s",
            'т' => b"t",
            'у' => b"u",
            'ф' => b"f",
            'х' => b"x",
            'ц' => b"c",
            'ч' => b"ch",
            'ш' => b"sh",
            'щ' => b"shh",
            'ъ' => b"",
            'ы' => b"y",
            'ь' => b"",
            'э' => b"e",
            'ю' => b"yu",
            'я' => b"ya",
            'А' => b"A",
            'Б' => b"B",
            'В' => b"V",
            'Г' => b"G",
            'Д' => b"D",
            'Е' => b"E",
            'Ё' => b"Yo",
            'Ж' => b"Zh",
            'З' => b"Z",
            'И' => b"I",
            'Й' => b"J",
            'К' => b"K",
            'Л' => b"L",
            'М' => b"M",
            'Н' => b"N",
            'О' => b"O",
            'П' => b"P",
            'Р' => b"R",
            'С' => b"S",
            'Т' => b"T",
            'У' => b"U",
            'Ф' => b"F",
            'Х' => b"X",
            'Ц' => b"C",
            'Ч' => b"Ch",
            'Ш' => b"Sh",
            'Щ' => b"Shh",
            'Ъ' => b"",
            'Ы' => b"Y",
            'Ь' => b"",
            'Э' => b"E",
            'Ю' => b"Yu",
            'Я' => b"Ya",

            // Additional symbols
            '\u{00A0}' => b" ",              // No-Break Space
            '\u{00B0}' => b"o",              // Degree Sign
            '\u{2026}' => b"...",            // Horizontal Ellipsis
            '\u{2103}' => b"oC",             // Degree Celsius
            '\u{2116}' => b"#",              // Numero Sign
            '\u{2013}' | '\u{2014}' => b"-", // En/Em Dash
            '\u{00AB}' | '\u{00BB}' | '\u{201C}' | '\u{201D}' => b"\"", // Quotation Marks

            _ => {
                if ch.is_ascii() {
                    #[allow(clippy::as_conversions)]
                    output.push(ch as u8);
                } else {
                    output.push(repl_char);
                }
                continue;
            }
        };

        if uppercase_word && matches!(ch, 'А'..='Я' | 'Ё') {
            output.extend(mapped.iter().map(u8::to_ascii_uppercase));
        } else {
            output.extend_from_slice(mapped);
        }
    }

    Cow::Owned(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ASCII_SYMBOLS: &str = r##" !"#$%&'()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[\]^_`abcdefghijklmnopqrstuvwxyz{|}~"##;
    const WHITESPACES: &str = " \t\r\n";

    #[test]
    fn encode_utf8() {
        const ENCODING: Encoding = Encoding::Utf8;

        assert!("".encode(ENCODING).is_empty());
        assert_eq!(ASCII_SYMBOLS.encode(ENCODING), ASCII_SYMBOLS.as_bytes());
        assert_eq!(WHITESPACES.encode(ENCODING), WHITESPACES.as_bytes());

        assert_eq!(
            "Тест ascii 🚧".encode(ENCODING),
            b"\xD0\xA2\xD0\xB5\xD1\x81\xD1\x82 ascii \xF0\x9F\x9A\xA7".as_slice()
        );
    }

    #[test]
    fn encode_cp866() {
        const ENCODING: Encoding = Encoding::Cp866;

        assert!("".encode(ENCODING).is_empty());
        assert_eq!(ASCII_SYMBOLS.encode(ENCODING), ASCII_SYMBOLS.as_bytes());
        assert_eq!(WHITESPACES.encode(ENCODING), WHITESPACES.as_bytes());

        assert_eq!(
            "Тест ascii".encode(ENCODING),
            b"\x92\xA5\xE1\xE2 ascii".as_slice()
        );
        assert_eq!(
            "Тест ascii 🚧".encode(ENCODING),
            b"\x92\xA5\xE1\xE2 ascii ?".as_slice()
        );
        assert_eq!(
            "Тест ascii 🚧".encode_with_repl(ENCODING, b'*'),
            b"\x92\xA5\xE1\xE2 ascii *".as_slice()
        );
    }

    #[test]
    fn encode_cp1251() {
        const ENCODING: Encoding = Encoding::Cp1251;

        assert!("".encode(ENCODING).is_empty());
        assert_eq!(ASCII_SYMBOLS.encode(ENCODING), ASCII_SYMBOLS.as_bytes());
        assert_eq!(WHITESPACES.encode(ENCODING), WHITESPACES.as_bytes());

        assert_eq!(
            "Тест ascii".encode(ENCODING),
            b"\xD2\xE5\xF1\xF2 ascii".as_slice()
        );
        assert_eq!(
            "Тест ascii 🚧".encode(ENCODING),
            b"\xD2\xE5\xF1\xF2 ascii ?".as_slice()
        );
        assert_eq!(
            "Тест ascii 🚧".encode_with_repl(ENCODING, b'*'),
            b"\xD2\xE5\xF1\xF2 ascii *".as_slice()
        );
    }

    #[test]
    fn encode_single_byte_multiple_replacements() {
        let input = "🚧☃Т🚧е☃ст🚧";
        assert_eq!(
            input.encode_with_repl(Encoding::Cp866, b'*'),
            b"**\x92*\xA5*\xE1\xE2*".as_slice()
        );
        assert_eq!(
            input.encode_with_repl(Encoding::Cp1251, b'*'),
            b"**\xD2*\xE5*\xF1\xF2*".as_slice()
        );
    }

    #[test]
    fn encode_translit_ru() {
        const ENCODING: Encoding = Encoding::TranslitRu;

        assert!("".encode(ENCODING).is_empty());
        assert_eq!(ASCII_SYMBOLS.encode(ENCODING), ASCII_SYMBOLS.as_bytes());
        assert_eq!(WHITESPACES.encode(ENCODING), WHITESPACES.as_bytes());

        assert_eq!("Тест ascii".encode(ENCODING), b"Test ascii".as_slice());
        assert_eq!("Тест ascii 🚧".encode(ENCODING), b"Test ascii ?".as_slice());
        assert_eq!(
            "Тест ascii 🚧".encode_with_repl(ENCODING, b'*'),
            b"Test ascii *".as_slice()
        );

        assert_eq!(
            "Щука, Эхо, Съезд, Юра, Ягода".encode(ENCODING),
            b"Shhuka, Exo, Sezd, Yura, Yagoda".as_slice()
        );
        assert_eq!(
            "Юлия, съешь ещё этих мягких французских булок из Йошкар-Олы, да выпей алтайского чаю".encode(ENCODING),
            b"Yuliya, sesh eshhyo etix myagkix francuzskix bulok iz Joshkar-Oly, da vypej altajskogo chayu".as_slice()
        );
    }

    #[test]
    fn encode_translit_ru_preserves_word_case() {
        assert_eq!(
            "ЩИТ, Щука, щука, сЩ, ЁЖ, ЧАЩА-Юг, ЯЩИК".encode(Encoding::TranslitRu),
            b"SHHIT, Shhuka, shhuka, sShh, YOZH, CHASHHA-Yug, YASHHIK".as_slice()
        );
    }

    #[test]
    fn decode_utf8() {
        const ENCODING: Encoding = Encoding::Utf8;

        assert!(b"".decode(ENCODING).is_empty());
        assert_eq!(ASCII_SYMBOLS.as_bytes().decode(ENCODING), ASCII_SYMBOLS);
        assert_eq!(WHITESPACES.as_bytes().decode(ENCODING), WHITESPACES);

        assert_eq!(
            b"\xD0\xA2\xD0\xB5\xD1\x81\xD1\x82 ascii".decode(ENCODING),
            "Тест ascii"
        );
        assert_eq!(
            b"\xD0\xA2\xD0\xB5\xD1\x81\xD1\x82 \xFF ascii".decode(ENCODING),
            "Тест � ascii"
        );
    }

    #[test]
    fn decode_cp866() {
        const ENCODING: Encoding = Encoding::Cp866;

        assert!(b"".decode(ENCODING).is_empty());
        assert_eq!(ASCII_SYMBOLS.as_bytes().decode(ENCODING), ASCII_SYMBOLS);
        assert_eq!(WHITESPACES.as_bytes().decode(ENCODING), WHITESPACES);

        assert_eq!(b"\x92\xA5\xE1\xE2 ascii".decode(ENCODING), "Тест ascii");
    }

    #[test]
    fn decode_cp1251() {
        const ENCODING: Encoding = Encoding::Cp1251;

        assert!(b"".decode(ENCODING).is_empty());
        assert_eq!(ASCII_SYMBOLS.as_bytes().decode(ENCODING), ASCII_SYMBOLS);
        assert_eq!(WHITESPACES.as_bytes().decode(ENCODING), WHITESPACES);

        assert_eq!(b"\xD2\xE5\xF1\xF2 ascii".decode(ENCODING), "Тест ascii");

        // 0x98 is undefined in cp1251. encoding_rs maps it to \u{98} as required by the WHATWG standard
        assert_eq!(b"\x98".decode(ENCODING), "\u{98}");
    }

    #[test]
    fn decode_translit_ru() {
        const ENCODING: Encoding = Encoding::TranslitRu;

        assert!(b"".decode(ENCODING).is_empty());
        assert_eq!(ASCII_SYMBOLS.as_bytes().decode(ENCODING), ASCII_SYMBOLS);
        assert_eq!(WHITESPACES.as_bytes().decode(ENCODING), WHITESPACES);

        assert_eq!(b"Test ascii".decode(ENCODING), "Test ascii");
    }
}
