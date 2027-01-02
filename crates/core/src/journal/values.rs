//! Numeric expressions and explicit units found in older Nomie notes.

fn expression(text: &str) -> Option<f64> {
    if let Ok(n) = text.parse::<f64>() {
        return n.is_finite().then_some(n);
    }
    let mut rest = text.trim();
    let mut total = 0.0;
    let mut term = 0.0;
    let mut op = '+';
    loop {
        let end = rest
            .char_indices()
            .skip(1)
            .find(|(_, c)| matches!(c, '+' | '-' | '*' | '/'))
            .map_or(rest.len(), |(i, _)| i);
        let (part, tail) = rest.split_at(end);
        let n = part.trim().parse::<f64>().ok()?;
        match op {
            '+' | '-' => {
                total += term;
                term = if op == '-' { -n } else { n };
            }
            '*' => term *= n,
            '/' => term /= n,
            _ => return None,
        }
        let Some(next) = tail.chars().next() else {
            let result = total + term;
            return result.is_finite().then_some(result);
        };
        op = next;
        rest = tail.strip_prefix(next)?.trim_start();
    }
}

fn unit(name: &str) -> Option<(&'static str, f64)> {
    Some(match name {
        "km" | "kilometer" | "kilometers" => ("distance", 1000.0),
        "m" | "meter" | "meters" => ("distance", 1.0),
        "mi" | "mile" | "miles" => ("distance", 1609.344),
        "kg" => ("mass", 1000.0),
        "g" => ("mass", 1.0),
        "lb" | "lbs" => ("mass", 453.592_37),
        "ml" => ("volume", 1.0),
        "l" => ("volume", 1000.0),
        "h" | "hr" | "hrs" | "hour" | "hours" => ("time", 3600.0),
        "min" | "mins" | "minute" | "minutes" => ("time", 60.0),
        "s" | "sec" | "seconds" => ("time", 1.0),
        _ => return None,
    })
}

pub(super) fn amount(text: &str, target: &str) -> Option<f64> {
    if let Some(n) = expression(text) {
        return Some(n);
    }
    let bare = text.trim_end_matches(|c: char| c.is_alphabetic() || c == '%');
    let suffix = text.strip_prefix(bare)?.to_lowercase();
    if suffix.is_empty() {
        return None;
    }
    let n = expression(bare.trim())?;
    let target = target.to_lowercase();
    if suffix == target {
        return Some(n);
    }
    let (from, scale) = unit(&suffix)?;
    let (to, divisor) = unit(&target)?;
    let result = n * scale / divisor;
    (from == to && result.is_finite()).then_some(result)
}
