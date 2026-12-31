//! Numbers as the user writes them, and the calculator of the search.

/// The signs in numbers, from the settings of Windows.
#[derive(Clone, Debug)]
pub struct Numbers {
    pub decimal: String,
    pub group: String,
}

impl Numbers {
    /// With at most (or exactly) this many decimals.
    pub fn write(&self, value: f64, decimals: usize, exactly: bool, groups: bool) -> String {
        let text = format!("{:.decimals$}", value.abs());
        let (whole, part) = text.split_once('.').unwrap_or((&text, ""));
        let part = if exactly {
            part
        } else {
            part.trim_end_matches('0')
        };
        let mut out = String::new();
        let zero = text.chars().all(|c| matches!(c, '0' | '.'));
        if value < 0.0 && !zero {
            out.push('-');
        }
        for (i, c) in whole.chars().enumerate() {
            if groups && i > 0 && (whole.len() - i) % 3 == 0 {
                out.push_str(&self.group);
            }
            out.push(c);
        }
        if !part.is_empty() {
            out.push_str(&self.decimal);
            out.push_str(part);
        }
        out
    }

    /// Up to four decimals, small numbers with four digits that matter.
    pub fn short(&self, value: f64) -> String {
        let a = value.abs();
        if a == 0.0 || a >= 0.001 {
            return self.write(value, if a >= 1000.0 { 2 } else { 4 }, false, true);
        }
        let power = a.log10().floor() as i32;
        if power >= -5 {
            return self.write(value, (3 - power) as usize, false, true);
        }
        let digits = self.write(value / 10f64.powi(power), 3, false, false);
        format!("{digits}E-{:02}", -power)
    }
}

/// `2 + 3 * (4 - 1)`; None when the text is something else, like a date or a phone number.
pub fn calculate(text: &str) -> Option<f64> {
    let text = join_groups(&text.to_lowercase().replace("sqrt", "√").replace("**", "^"));
    let text = text.as_str();
    let known = |c: char| c.is_ascii_digit() || c.is_whitespace() || ".,+-*/()%x×÷^√".contains(c);
    if text.chars().count() < 2 || !text.chars().all(known) || !has_operator(text) {
        return None;
    }
    let chars: Vec<char> = text.chars().filter(|c| !c.is_whitespace()).collect();
    // "1 2" is not a number
    let words: Vec<&str> = text.split_whitespace().collect();
    let digit = |c: Option<char>| c.is_some_and(|c| c.is_ascii_digit());
    let broken = |w: &[&str]| digit(w[0].chars().last()) && digit(w[1].chars().next());
    if words.windows(2).any(broken) {
        return None;
    }
    let mut p = Parser(&chars);
    let value = p.sum()?;
    (p.0.is_empty() && value.is_finite()).then_some(value)
}

/// "10 000" is one number: a space between one to three digits and exactly three.
fn join_groups(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let digits = |from: usize| {
        let rest = chars.get(from..).unwrap_or_default();
        rest.iter().take_while(|c| c.is_ascii_digit()).count()
    };
    let mut out = String::new();
    // digits of the group being read; none after a decimal sign
    let (mut group, mut decimals) = (0, false);
    for (i, &c) in chars.iter().enumerate() {
        if c.is_whitespace() && !decimals && (1..=3).contains(&group) && digits(i + 1) == 3 {
            group = 0;
            continue;
        }
        (group, decimals) = match c {
            '0'..='9' => (group + 1, decimals),
            '.' | ',' => (0, true),
            _ => (0, false),
        };
        out.push(c);
    }
    out
}

/// An operator between two numbers. A minus needs spaces around it: 2024-10 is no expression.
fn has_operator(text: &str) -> bool {
    if text
        .find('(')
        .zip(text.rfind(')'))
        .is_some_and(|(a, b)| a < b)
    {
        return true;
    }
    if text.contains('√') {
        return true;
    }
    let chars: Vec<char> = text.chars().collect();
    (0..chars.len()).any(|i| {
        let before = chars[..i].iter().rev().find(|c| !c.is_whitespace());
        let after = chars[i + 1..].iter().find(|c| !c.is_whitespace());
        let digit = |c: Option<&char>| c.is_some_and(char::is_ascii_digit);
        let space = |c: Option<&char>| c.is_some_and(|c| c.is_whitespace());
        match chars[i] {
            '+' | '*' | '/' | '%' | 'x' | '×' | '÷' | '^' => {
                (digit(before) || chars[i] != '%' && before == Some(&'%'))
                    && (digit(after) || after == Some(&'('))
            }
            '-' => {
                let spaces = i > 0 && space(chars.get(i - 1)) && space(chars.get(i + 1));
                spaces && digit(before) && digit(after)
            }
            _ => false,
        }
    })
}

struct Parser<'a>(&'a [char]);

impl Parser<'_> {
    fn take(&mut self, signs: &str) -> Option<char> {
        let c = *self.0.first()?;
        signs.contains(c).then(|| {
            self.0 = &self.0[1..];
            c
        })
    }

    fn sum(&mut self) -> Option<f64> {
        let mut value = self.product()?;
        while let Some(sign) = self.take("+-") {
            // "100 + 10%" adds ten percent of the hundred
            let part = self.share();
            let next = match part {
                Some(share) => value * share,
                None => self.product()?,
            };
            value += if sign == '+' { next } else { -next };
        }
        Some(value)
    }

    /// A plain number with `%` behind it that ends the expression or stands before the next `+`, `-` or `)`.
    fn share(&mut self) -> Option<f64> {
        let before = self.0;
        let share = self
            .number()
            .filter(|_| self.percent() && self.0.first().is_none_or(|c| "+-)".contains(*c)));
        if share.is_none() {
            self.0 = before;
        }
        share.map(|n| n / 100.0)
    }

    /// The sign of a percent, not of a remainder: no number follows.
    fn percent(&mut self) -> bool {
        let alone = |c: &char| !c.is_ascii_digit() && !"(.,√".contains(*c);
        self.0.first() == Some(&'%') && self.0.get(1).is_none_or(alone) && self.take("%").is_some()
    }

    fn factor(&mut self) -> Option<f64> {
        let value = self.single()?;
        Some(if self.percent() { value / 100.0 } else { value })
    }

    fn product(&mut self) -> Option<f64> {
        let mut value = self.factor()?;
        while let Some(sign) = self.take("*x×/÷%") {
            let next = self.factor()?;
            match sign {
                '/' | '÷' => value /= next,
                '%' => value %= next,
                _ => value *= next,
            }
        }
        Some(value)
    }

    /// A number with its sign, root and power: `-2^2` is -4, `2^3^2` is 2^9.
    fn single(&mut self) -> Option<f64> {
        match self.take("+-") {
            Some('+') => return self.single(),
            Some(_) => return self.single().map(|v| -v),
            None => {}
        }
        let value = match self.take("√(") {
            Some('√') => return self.single().map(f64::sqrt),
            Some(_) => {
                let value = self.sum()?;
                self.take(")")?;
                value
            }
            None => self.number()?,
        };
        match self.take("^") {
            Some(_) => self.single().map(|power| value.powf(power)),
            None => Some(value),
        }
    }

    fn number(&mut self) -> Option<f64> {
        let digit = |c: &char| c.is_ascii_digit() || matches!(c, '.' | ',');
        let end = self.0.iter().position(|c| !digit(c));
        let (number, rest) = self.0.split_at(end.unwrap_or(self.0.len()));
        self.0 = rest;
        let text: String = number.iter().collect();
        text.replace(',', ".").parse().ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expressions() {
        for (text, value) in [
            ("1+1", 2.0),
            ("2 + 3 * (4 - 1)", 11.0),
            ("2,5 x 4", 10.0),
            ("7/2", 3.5),
            ("(-2 * -3)", 6.0),
            ("10 % 4", 2.0),
            ("10 - 4", 6.0),
            ("10 000*2", 20_000.0),
            ("1 234 567 + 1", 1_234_568.0),
            ("100+10%", 110.0),
            ("200 - 25% + 1", 151.0),
            ("200*15%", 30.0),
            ("50% * 8", 4.0),
            ("2^10", 1024.0),
            ("2**3", 8.0),
            ("2^3^2", 512.0),
            ("0 - 2^2", -4.0),
            ("sqrt(16)+1", 5.0),
            ("√9", 3.0),
        ] {
            assert_eq!(calculate(text), Some(value), "{text}");
        }
        for text in [
            "2024-10",
            "777 123 456",
            "√(0-4)",
            "1 0000 + 1",
            "1,5 000 + 1",
            "123",
            "1/0",
            "1+",
            "10%",
            "1 2 + 3",
            "a+b",
            "()",
            "(+)",
            "1.2.3+1",
        ] {
            assert_eq!(calculate(text), None, "{text}");
        }
    }

    #[test]
    fn written_as_the_user_does() {
        let n = Numbers {
            decimal: ",".into(),
            group: " ".into(),
        };
        assert_eq!(n.short(1234567.891), "1 234 567,89");
        assert_eq!(n.short(-0.5), "-0,5");
        assert_eq!(n.short(0.00012345), "0,0001234");
        assert_eq!(n.short(0.0000001), "1E-07");
        assert_eq!(n.write(5.0, 2, true, true), "5,00");
        assert_eq!(n.write(-0.001, 2, false, true), "0");
    }
}
