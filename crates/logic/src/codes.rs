//! The one-time code in a message ("Your code is 482 913"). It is looked for each time it is shown, never kept.

/// Words a code is called by.
const NAMES: [&str; 16] = [
    "code", "codes", "kód", "kod", "kódem", "kódu", "kódom", "pin", "otp", "tan", "heslo",
    "passcode", "password", "código", "codice", "codigo",
];
const STARTS: [&str; 7] = [
    "ověřovac",
    "overovac",
    "verifi",
    "authenti",
    "autoriza",
    "jednoráz",
    "two-factor",
];
const ENDS: [&str; 3] = ["code", "passwort", "kode"];
/// Codes of another kind.
const OTHER: [&str; 10] = [
    "slev", "discount", "promo", "coupon", "kupón", "kupon", "voucher", "zľav", "postal", "zip",
];
/// The most letters between the word and the code.
const FAR: usize = 60;

fn names_a_code(word: &str) -> bool {
    NAMES.contains(&word)
        || STARTS.iter().any(|s| word.starts_with(s))
        || ENDS.iter().any(|e| word.ends_with(e))
}

struct Run {
    from: usize,
    to: usize,
}

/// The letters and digits next to each other.
fn runs(text: &[char]) -> Vec<Run> {
    let mut all: Vec<Run> = vec![];
    for (i, c) in text.iter().enumerate() {
        if !c.is_alphanumeric() {
            continue;
        }
        match all.last_mut() {
            Some(last) if last.to == i => last.to = i + 1,
            _ => all.push(Run { from: i, to: i + 1 }),
        }
    }
    all
}

/// The code, without the space or the dash in its middle.
pub fn find(text: &str) -> Option<String> {
    let text: Vec<char> = text.chars().collect();
    let runs = runs(&text);
    let word = |r: &Run| text[r.from..r.to].iter().collect::<String>();
    let small: Vec<String> = runs.iter().map(|r| word(r).to_lowercase()).collect();
    if small.iter().any(|w| OTHER.iter().any(|o| w.starts_with(o))) {
        return None;
    }
    let names: Vec<&Run> = runs
        .iter()
        .zip(&small)
        .filter(|(_, w)| names_a_code(w))
        .map(|(r, _)| r)
        .collect();
    if names.is_empty() {
        return None;
    }
    let digits = |r: &Run| text[r.from..r.to].iter().all(char::is_ascii_digit);
    let near = |a: &Run, b: &Run| b.from == a.to + 1 && matches!(text[a.to], ' ' | '-' | '\u{A0}');
    let mut found: Vec<(usize, String)> = vec![];
    let mut i = 0;
    while i < runs.len() {
        // groups of digits one after another: 482 913 is one code, a longer row is a phone number or a date
        let mut end = i + 1;
        if digits(&runs[i]) {
            while end < runs.len() && digits(&runs[end]) && near(&runs[end - 1], &runs[end]) {
                end += 1;
            }
        }
        let row = &runs[i..end];
        i = end;
        let whole = match row {
            [_, _, _, ..] => continue,
            [a, b] if a.to - a.from == 3 && b.to - b.from == 3 => vec![(a.from, b.to)],
            _ => row.iter().map(|r| (r.from, r.to)).collect(),
        };
        for (from, to) in whole {
            let code: String = text[from..to]
                .iter()
                .filter(|c| c.is_alphanumeric())
                .collect();
            if let Some(far) = distance(&text, &names, from, to).filter(|_| like_a_code(&code))
                && !(is_year(&code) && far > 5)
            {
                found.push((far, code));
            }
        }
    }
    found.into_iter().min_by_key(|f| f.0).map(|f| f.1)
}

/// Four to eight digits, or capitals and digits mixed.
fn like_a_code(code: &str) -> bool {
    let digits = code.bytes().filter(u8::is_ascii_digit).count();
    let capitals = code.bytes().filter(u8::is_ascii_uppercase).count();
    match code.len() {
        4..=8 if digits == code.len() => true,
        5..=8 => digits >= 2 && capitals >= 1 && digits + capitals == code.len(),
        _ => false,
    }
}

fn is_year(code: &str) -> bool {
    code.len() == 4 && (code.starts_with("19") || code.starts_with("20"))
}

/// How far the nearest word for a code is; none for an amount of money, a time, a part of an address or of a longer
/// number.
fn distance(text: &[char], names: &[&Run], from: usize, to: usize) -> Option<usize> {
    let before = from.checked_sub(1).map(|i| text[i]);
    let before_that = from.checked_sub(2).map(|i| text[i]);
    let after = text.get(to).copied();
    let digit = |c: Option<char>| c.is_some_and(|c| c.is_ascii_digit());
    let after_that = digit(text.get(to + 1).copied());
    if matches!(before, Some('$' | '€' | '£' | '#' | '+' | '@' | '/' | '='))
        || matches!(before, Some('.' | ',' | ':')) && digit(before_that)
        || matches!(after, Some('%' | '@' | '/' | '€' | '$'))
        || matches!(after, Some('.' | ',' | ':' | '-')) && after_that
    {
        return None;
    }
    let rest: String = text[to..].iter().take(5).collect::<String>().to_lowercase();
    if [" kč", " czk", " eur", " usd", " €", " %", " ,-"]
        .iter()
        .any(|m| rest.starts_with(m))
    {
        return None;
    }
    names
        .iter()
        .filter(|n| n.from != from)
        .map(|n| match n.to <= from {
            true => from - n.to,
            // "482913 is your code": rather the one after the word
            false => n.from.saturating_sub(to) + 6,
        })
        .min()
        .filter(|far| *far <= FAR)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_of_messages() {
        for (text, code) in [
            ("Your verification code is 482913.", "482913"),
            ("Váš ověřovací kód: 482 913", "482913"),
            ("G-771204 is your Google verification code.", "771204"),
            ("Kód pro přihlášení 7391, platí do 14:35", "7391"),
            ("Steam Guard\nPřihlašovací kód: R7KQ2", "R7KQ2"),
            ("Order 771204 was sent. Your code is 7391", "7391"),
            ("Platba 1500 Kč, potvrďte kódem 55120934", "55120934"),
            ("Your PIN: 2024", "2024"),
            ("Code: 123-456 expires in 10 minutes", "123456"),
        ] {
            assert_eq!(find(text).as_deref(), Some(code), "{text}");
        }
    }

    #[test]
    fn no_codes() {
        for text in [
            "",
            "Order 771204 was sent",
            "Slevový kód LETO2026 na 1000 Kč",
            "The code review of 2026 is done",
            "Code of conduct, call +420 777 123 456",
            "Kód zboží stojí 1500 Kč",
            "New shopping opinions 123456",
            "The code froze on 2026-12-31 at 12:30",
            "password",
        ] {
            assert_eq!(find(text), None, "{text}");
        }
    }
}
