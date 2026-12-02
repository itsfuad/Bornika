//! Bijoy 2000 glyph slots as UTF-8 text, for display with SutonnyMJ.

const HASANT: char = '্';
const NUKTA: char = '\u{09bc}';
const ZWNJ: char = '\u{200c}';
const ZWJ: char = '\u{200d}';

pub(crate) fn encode(text: &str) -> String {
    // These three decompositions have the same legacy slots as the single letters.
    let normalized;
    let mut rest = if text.contains(NUKTA) {
        normalized = text.replace("ড়", "ড়").replace("ঢ়", "ঢ়").replace("য়", "য়");
        normalized.as_str()
    } else {
        text
    };
    let mut output = String::with_capacity(text.len());
    let mut front = true;

    while let Some(c) = rest.chars().next() {
        if let Some(kar) = take_kar(&mut rest) {
            let (before, after) = kar_slots(kar, "", true);
            output.push_str(before);
            output.push_str(after);
            front = false;
            continue;
        }

        let start = rest;
        rest = &rest[c.len_utf8()..];
        if is_consonant(c) || matches!(c, 'অ'..='ঋ' | 'এ' | 'ঐ' | 'ও' | 'ঔ') {
            if c == 'র' {
                if let Some(tail) = rest.strip_prefix(HASANT) {
                    if !tail.starts_with(|c| matches!(c, '\u{0980}'..='\u{09ff}' | ZWNJ | ZWJ)) {
                        output.push('©');
                        rest = tail;
                        front = false;
                        continue;
                    }
                }
            }

            if let Some(tail) = start
                .strip_prefix("র\u{200d}্য")
                .or_else(|| start.strip_prefix("র\u{200c}্য"))
            {
                rest = tail;
            } else {
                rest = rest.strip_prefix(NUKTA).unwrap_or(rest);
                while let Some(tail) = rest.strip_prefix(HASANT) {
                    let Some(next) = tail.chars().next().filter(|&c| is_consonant(c)) else {
                        break;
                    };
                    rest = &tail[next.len_utf8()..];
                    rest = rest.strip_prefix(NUKTA).unwrap_or(rest);
                }
            }

            let cluster = &start[..start.len() - rest.len()];
            if let Some(kar) = take_kar(&mut rest) {
                match (cluster, kar) {
                    ("গ", 'ু') => output.push('¸'),
                    ("শ", 'ু') => output.push('ï'),
                    ("হ", 'ু') => output.push('û'),
                    ("হ", 'ৃ') => output.push('ü'),
                    ("ন্ত", 'ু') => output.push_str("š‘"),
                    ("স্ত", 'ু') => output.push_str("¯‘"),
                    _ => {
                        let (before, after) = kar_slots(kar, cluster, front);
                        output.push_str(before);
                        write_cluster(cluster, &mut output);
                        output.push_str(after);
                    }
                }
            } else {
                write_cluster(cluster, &mut output);
            }
            front = false;
        } else if c == HASANT {
            let mut trailing = rest.chars();
            let fola = match trailing.next() {
                Some('ন') => Some('œ'),
                Some('ণ') => Some('è'),
                Some('ব') => Some('¡'),
                Some('ম') => Some('¥'),
                Some('য') => Some('¨'),
                Some('র') => Some('ª'),
                Some('ল') => Some('¬'),
                _ => None,
            };
            if let Some(glyph) = fola {
                rest = trailing.as_str();
                let (before, after) =
                    take_kar(&mut rest).map_or(("", ""), |kar| kar_slots(kar, "", front));
                output.push_str(before);
                output.push(glyph);
                output.push_str(after);
            } else {
                output.push('&');
                // In Unicode this joiner requests a visible hasant, already emitted above.
                rest = rest.strip_prefix(ZWNJ).unwrap_or(rest);
            }
            front = false;
        } else {
            write_basic(c, &mut output);
            if !matches!(c, 'ঁ' | 'ং' | 'ঃ' | ZWNJ | ZWJ) {
                front = true;
            }
        }
    }

    output
}

fn is_consonant(c: char) -> bool {
    matches!(c, 'ক'..='ন' | 'প'..='র' | 'ল' | 'শ'..='হ' | 'ড়' | 'ঢ়' | 'য়' | 'ৎ')
}

fn take_kar(rest: &mut &str) -> Option<char> {
    let kar = rest.chars().next()?;
    if !matches!(
        kar,
        'া' | 'ি' | 'ী' | 'ু' | 'ূ' | 'ৃ' | 'ে' | 'ৈ' | 'ো' | 'ৌ' | 'ৗ'
    ) {
        return None;
    }
    *rest = &rest[kar.len_utf8()..];
    if kar == 'ে' {
        if let Some(tail) = rest.strip_prefix('া') {
            *rest = tail;
            return Some('ো');
        }
        if let Some(tail) = rest.strip_prefix('ৗ') {
            *rest = tail;
            return Some('ৌ');
        }
    }
    Some(kar)
}

fn kar_slots(kar: char, cluster: &str, front: bool) -> (&'static str, &'static str) {
    let e = if front { "†" } else { "‡" };
    let last = cluster.chars().next_back();
    let right = matches!(
        last,
        Some(
            'খ' | 'গ'
                | 'ঘ'
                | 'ন'
                | 'ণ'
                | 'থ'
                | 'দ'
                | 'ধ'
                | 'প'
                | 'ব'
                | 'ম'
                | 'য'
                | 'র'
                | 'ল'
                | 'শ'
                | 'ষ'
                | 'স'
                | 'হ'
                | 'য়'
        )
    );
    let high_u = || {
        cluster == "র"
            || [
                "শ্র",
                "দ্র",
                "গ্র",
                "ত্র",
                "জ্র",
                "থ্র",
                "ধ্র",
                "প্র",
                "ব্র",
                "ভ্র",
                "ম্র",
                "স্র",
                "ম্প্র",
                "ষ্প্র",
                "স্প্র",
                "গ্ল",
                "প্ল",
                "ব্ল",
                "শ্ল",
                "স্ল",
                "স্প্ল",
            ]
            .iter()
            .any(|suffix| cluster.ends_with(suffix))
    };
    match kar {
        'া' => ("", "v"),
        'ি' => ("w", ""),
        'ী' => ("", "x"),
        'ু' if high_u() => ("", "“"),
        'ু' if matches!(last, Some('ড়' | 'ঢ়')) => ("", "–"),
        'ু' if right && !cluster.ends_with("ক্ষ") && !cluster.ends_with("ষ্ণ") => {
            ("", "y")
        }
        'ু' => ("", "z"),
        'ূ' if high_u() => ("", "ƒ"),
        'ূ' if right && !cluster.ends_with("ক্ষ") => ("", "~"),
        'ূ' => ("", "‚"),
        'ৃ' if right => ("", "„"),
        'ৃ' => ("", "…"),
        'ে' => (e, ""),
        'ৈ' if front => ("ˆ", ""),
        'ৈ' => ("‰", ""),
        'ো' => (e, "v"),
        'ৌ' => (e, "Š"),
        _ => ("", "Š"), // The only other kar accepted by take_kar is ৗ.
    }
}

fn write_cluster(cluster: &str, output: &mut String) {
    if matches!(cluster, "র\u{200d}্য" | "র\u{200c}্য") {
        output.push_str("i¨");
        return;
    }

    let (base, reph) = match cluster.strip_prefix("র্") {
        Some(base) => (base, true),
        None => (cluster, false),
    };
    let (base, ya) = match base.strip_suffix("্য") {
        Some(base) => (base, true),
        None => (base, false),
    };
    if let Some(glyphs) = conjunct(base) {
        output.push_str(glyphs);
    } else {
        for c in base.chars() {
            write_basic(c, output);
        }
    }
    if ya {
        output.push('¨');
    }
    if reph {
        output.push('©');
    }
}

fn write_basic(c: char, output: &mut String) {
    let glyph = match c {
        '০'..='৯' => (b'0' + (c as u32 - '০' as u32) as u8) as char,
        'আ' => {
            output.push('A');
            'v'
        }
        'অ' => 'A',
        'ই' => 'B',
        'ঈ' => 'C',
        'উ' => 'D',
        'ঊ' => 'E',
        'ঋ' => 'F',
        'এ' => 'G',
        'ঐ' => 'H',
        'ও' => 'I',
        'ঔ' => 'J',
        'ক' => 'K',
        'খ' => 'L',
        'গ' => 'M',
        'ঘ' => 'N',
        'ঙ' => 'O',
        'চ' => 'P',
        'ছ' => 'Q',
        'জ' => 'R',
        'ঝ' => 'S',
        'ঞ' => 'T',
        'ট' => 'U',
        'ঠ' => 'V',
        'ড' => 'W',
        'ঢ' => 'X',
        'ণ' => 'Y',
        'ত' => 'Z',
        'থ' => '_',
        'দ' => '`',
        'ধ' => 'a',
        'ন' => 'b',
        'প' => 'c',
        'ফ' => 'd',
        'ব' => 'e',
        'ভ' => 'f',
        'ম' => 'g',
        'য' => 'h',
        'র' => 'i',
        'ল' => 'j',
        'শ' => 'k',
        'ষ' => 'l',
        'স' => 'm',
        'হ' => 'n',
        'ড়' => 'o',
        'ঢ়' => 'p',
        'য়' => 'q',
        'ৎ' => 'r',
        'ং' => 's',
        'ঃ' => 't',
        'ঁ' => 'u',
        HASANT => '&',
        '৳' => '$',
        '।' => '|',
        '॥' => '\\',
        '“' => 'Ò',
        '”' => 'Ó',
        '‘' => 'Ô',
        '’' => 'Õ',
        _ => c,
    };
    output.push(glyph);
}

// Conjunct data adapted from Poriborton 0.2.3, src/bijoy2000.rs:
// https://github.com/OpenBangla/poriborton/blob/cf927103af12cb406db51e79ad5d03afce72d43f/src/bijoy2000.rs
//
// MIT License
// Copyright (c) 2021 OpenBangla
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to deal
// in the Software without restriction, including without limitation the rights
// to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
// copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in all
// copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
// SOFTWARE.
fn conjunct(cluster: &str) -> Option<&'static str> {
    Some(match cluster {
        "স্প্র" => "¯cÖ",
        "স্ত্র" => "¯¿",
        "স্ত্ব" => "¯—¡",
        "স্ট্র" => "÷ª",
        "স্ক্র" => "¯Œ",
        "ষ্প্র" => "®cÖ",
        "ষ্ট্র" => "óª",
        "ষ্ক্র" => "®Œ",
        "ষ্ক্ব" => "®‹¡",
        // In SutonnyMJ, neither soft hyphen nor U+2212 draws l-fola; use ¬.
        "শ্ল" => "k¬",
        "ম্ভ্র" => "¤£",
        "ম্ব্র" => "¤^ª",
        "ম্প্র" => "¤cÖ",
        "ন্ধ্র" => "Üª",
        "ন্দ্র" => "›`ª",
        "ন্দ্ব" => "›Ø",
        "ন্থ্র" => "š’ª",
        "ন্ত্র" => "š¿",
        "ন্ত্ব" => "š—¡",
        "ন্ড্র" => "Ûª",
        "ন্ট্র" => "›Uª",
        "ন্স" => "Ý",
        "দ্ভ্র" => "™£",
        "দ্দ্ব" => "Ï¡",
        "ত্ত্র" => "Ë«",
        "ত্ত্ব" => "Ë¡",
        "ণ্ড্র" => "Êª",
        "জ্জ্ব" => "¾¡",
        "চ্ছ্র" => "”Qª",
        "চ্ছ্ব" => "”Q¡",
        "ঙ্ঘ্র" => "•Nª",
        "ঙ্ক্ষ" => "•¶",
        "গ্ধ্র" => "»ª",
        "ক্ষ্ম" => "²",
        "ক্ষ্ব" => "¶¡",
        "ক্ষ্ণ" => "¶è",
        "ক্ত্র" => "³«",
        "ক্ট্র" => "±ª",
        "হ্র" => "nª",
        "হ্ম" => "þ",
        "হ্ব" => "nŸ",
        "হ্ন" => "ý",
        "হ্ণ" => "nœ",
        "হ্ল" => "n¬",
        "স্ল" => "¯¬",
        "স্র" => "mª",
        "স্ম" => "¯§",
        "স্ব" => "¯^",
        "স্ফ" => "ù",
        "স্প" => "¯c",
        "স্প্ল" => "¯c¬",
        "স্ন" => "ø",
        "স্থ" => "¯’",
        "স্ত" => "¯—",
        "স্ট" => "÷",
        "স্খ" => "ö",
        "স্ক" => "¯‹",
        "ষ্ম" => "®§",
        "ষ্ব" => "®^",
        "ষ্ফ" => "õ",
        "ষ্প" => "®c",
        "ষ্ণ" => "ò",
        "ষ্ণ্ব" => "ò¡",
        "ষ্ঠ" => "ô",
        "ষ্ট" => "ó",
        "ষ্ক" => "®‹",
        "শ্র" => "kª",
        "শ্ম" => "k¥",
        "শ্ব" => "k¦",
        "শ্ন" => "kœ",
        "শ্ছ" => "ñ",
        "শ্চ" => "ð",
        "ল্ল" => "j¬",
        "ল্ম" => "j¥",
        "ল্ব" => "j¡",
        "ল্প" => "í",
        "ল্ড" => "ì",
        "ল্ট" => "ë",
        "ল্গ" => "ê",
        "ল্ক" => "é",
        "ল্ভ" => "j¢",
        "ল্ফ" => "î",
        "ম্ল" => "¤¬",
        "ম্র" => "gª",
        "ম্ম" => "¤§",
        "ম্ভ" => "¤¢",
        "ম্ব" => "¤^",
        "ম্ফ" => "ç",
        "ম্প" => "¤c",
        "ম্ন" => "æ",
        "ভ্র" => "å",
        "ভ্ব" => "f¡",
        "ভ্ল" => "f¬",
        "ব্র" => "eª",
        "ব্ব" => "eŸ",
        "ব্ধ" => "ä",
        "ব্দ" => "ã",
        "ব্জ" => "â",
        "ব্ল" => "e¬",
        "ফ্ল" => "d¬",
        "ফ্র" => "d«",
        "প্স" => "á",
        "প্র" => "cÖ",
        "প্প" => "à",
        "প্ল" => "c¬",
        "প্ন" => "cœ",
        "প্ত" => "ß",
        "প্ট" => "Þ",
        "ন্ম" => "b¥",
        "ন্ব" => "š^",
        "ন্ন" => "bœ",
        "ন্হ" => "›n",
        "ন্ধ" => "Ü",
        "ন্দ" => "›`",
        "ন্থ" => "š’",
        "ন্ত" => "š—",
        "ন্ড" => "Û",
        "ন্ঠ" => "Ú",
        "ন্ট" => "›U",
        "ধ্র" => "aª",
        "ধ্ম" => "a¥",
        "ধ্ব" => "aŸ",
        "ধ্ন" => "aœ",
        "দ্র" => "`ª",
        "দ্ম" => "Ù",
        "দ্ভ" => "™¢",
        "দ্ব" => "Ø",
        "দ্ধ" => "×",
        "দ্দ" => "Ï",
        "দ্ঘ" => "™N",
        "দ্গ" => "˜M",
        "থ্র" => "_ª",
        "থ্ব" => "_¡",
        "ত্র" => "Î",
        "ত্ম" => "Í",
        "ত্ব" => "Z¡",
        "ত্ন" => "Zœ",
        "ত্থ" => "Ì",
        "ত্ত" => "Ë",
        "ণ্ম" => "Y¥",
        "ণ্ব" => "Y¡",
        "ণ্ণ" => "Yè",

        "ণ্ড" => "Ê",
        "ণ্ঠ" => "É",
        "ণ্ট" => "È",
        "ঢ্র" => "Xª",
        "ড্র" => "Wª",
        "ড্ব" => "W¡",
        "ড্ড" => "Ç",
        "ড্ম" => "W¥",
        "ন্ড্ব" => "Û¡",
        "ট্র" => "Uª",
        "ট্ম" => "U¥",
        "ট্ব" => "U¡",
        "ট্ট" => "Æ",
        "ঞ্ঝ" => "Å",
        "ঞ্জ" => "Ä",
        "ঞ্ছ" => "Ã",
        "ঞ্চ" => "Â",
        "জ্র" => "Rª",
        "জ্ব" => "R¡",
        "জ্ঞ" => "Á",
        "জ্ঝ" => "À",
        "জ্জ" => "¾",
        "চ্ব" => "”¡",
        "চ্ঞ" => "”T",
        "চ্ছ" => "”Q",
        "চ্চ" => "”P",
        "ঙ্ম" => "•g",
        "ঙ্ঘ" => "•N",
        "ঙ্গ" => "½",
        "ঙ্খ" => "•L",
        "ঙ্ক" => "¼",
        "ঘ্র" => "Nª",
        "ঘ্ন" => "Nœ",
        "গ্র" => "MÖ",
        "গ্ম" => "M¥",
        "গ্ব" => "M¦",
        "গ্ন" => "Mœ",
        "গ্ল" => "M¬",
        "গ্ধ" => "»",
        "খ্র" => "Lª",
        "ক্স" => "·",
        "ক্ষ" => "¶",
        "ক্ল" => "K¬",
        "ক্ন" => "Kè",
        "ক্র" => "µ",
        "ক্ম" => "´",
        "ক্ব" => "K¡",
        "ক্ত" => "³",
        "ক্ট" => "±",
        "ক্ক" => "°",
        "ড়্গ" => "ÿ",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::encode;

    #[test]
    fn common_words() {
        for (input, expected) in [
            ("বাংলা", "evsjv"),
            ("আমি বাংলায় গান গাই", "Avwg evsjvq Mvb MvB"),
            ("ক্ষেত্রে", "†¶‡Î"),
            ("অ্যাম্বুলেন্স", "A¨v¤^y‡jÝ"),
            ("ভর্ৎসনাপূর্ণ", "fr©mbvc~Y©"),
            ("কিন্তু বস্তু কুরু", "wKš‘ e¯‘ Kzi“"),
            ("ব্লক প্লাবন ক্লাস", "e¬K c¬veb K¬vm"),
            ("র‍্যাব র‌্যাব", "i¨ve i¨ve"),
            ("বাড়ি আষাঢ় বাংলায়", "evwo Avlvp evsjvq"),
            ("কৌতুক", "†KŠZzK"),
            ("কৌতুক", "†KŠZzK"),
        ] {
            assert_eq!(encode(input), expected, "{input}");
        }
    }

    #[test]
    fn bare_forms() {
        for (input, expected) in [
            ("া", "v"),
            ("ি", "w"),
            ("ী", "x"),
            ("ু", "z"),
            ("ূ", "‚"),
            ("ৃ", "…"),
            ("ে", "†"),
            ("ৈ", "ˆ"),
            ("ো", "†v"),
            ("ৌ", "†Š"),
            ("ৗ", "Š"),
            ("্ন", "œ"),
            ("্ণ", "è"),
            ("্ব", "¡"),
            ("্ম", "¥"),
            ("্য", "¨"),
            ("্র", "ª"),
            ("্ল", "¬"),
            ("্যি", "w¨"),
            ("্বো", "†¡v"),
            ("র্", "©"),
            ("্", "&"),
            ("ঁ", "u"),
            ("ং", "s"),
            ("ঃ", "t"),
            ("ৎ", "r"),
        ] {
            assert_eq!(encode(input), expected, "{input:?}");
        }
    }

    #[test]
    fn punctuation_and_reph_boundaries() {
        assert_eq!(
            encode("০১২৩৪৫৬৭৮৯ ৳।॥ :ঃ ‘ক’ “খ” /?!"),
            "0123456789 $|\\ :t ÔKÕ ÒLÓ /?!"
        );
        assert_eq!(encode("র্ক র্কে র্, ক্, র্‌ ক্‌র"), "K© †K© ©, K&, i& K&i");
    }

    #[test]
    fn unknown_text_is_not_dropped() {
        assert_eq!(encode("ক্প ক্তু ক্ত ক্প্তু ণ্ঢ"), "K&c ³z ³ K&c&Zz Y&X");
        assert_eq!(encode("র্ক্পে ক্প্য ক্প্"), "†K&c© K&c¨ K&c&");
        assert_eq!(encode("ক্ 😀 ক্‍প জ় ঌ"), "K& 😀 K&\u{200d}c R\u{09bc} ঌ");
        assert_eq!(encode(""), "");
    }
}
