//! Number and string formats that match the original reports.

/// One decimal place, like "%.1f".
pub fn fmt1(x: f64) -> String {
    if x.is_nan() {
        "nan".to_string()
    } else {
        format!("{:.1}", x)
    }
}

/// One decimal place, or "n/a" when there is no value.
pub fn f1(x: Option<f64>) -> String {
    match x {
        Some(v) => fmt1(v),
        None => "n/a".to_string(),
    }
}

/// A fraction as a percent with one decimal place, for example 0.875 -> "87.5%".
pub fn pct(x: f64) -> String {
    format!("{}%", fmt1(100.0 * x))
}

/// The shortest text that reads back as the same float, in the form of a Python float repr:
/// "75.0", "0.09452865480086614", "1e-05", "1e+16".
pub fn py_float_repr(x: f64) -> String {
    if x.is_nan() {
        return "nan".to_string();
    }
    if x.is_infinite() {
        return if x > 0.0 { "inf".to_string() } else { "-inf".to_string() };
    }
    // "{:e}" gives the shortest round-trip digits, for example "-1.2345e3" or "0e0".
    let sci = format!("{:e}", x);
    let (mant, exp) = match sci.split_once('e') {
        Some((m, e)) => (m.to_string(), e.parse::<i32>().unwrap_or(0)),
        None => (sci.clone(), 0),
    };
    let sign = if mant.starts_with('-') { "-" } else { "" };
    let digits: String = mant.chars().filter(|c| c.is_ascii_digit()).collect();
    if (-4..16).contains(&exp) {
        let body = if exp >= 0 {
            let int_len = exp as usize + 1;
            if digits.len() > int_len {
                format!("{}.{}", &digits[..int_len], &digits[int_len..])
            } else {
                format!("{}{}.0", digits, "0".repeat(int_len - digits.len()))
            }
        } else {
            format!("0.{}{}", "0".repeat((-exp - 1) as usize), digits)
        };
        format!("{}{}", sign, body)
    } else {
        let mut m = digits[..1].to_string();
        if digits.len() > 1 {
            m.push('.');
            m.push_str(&digits[1..]);
        }
        let esign = if exp < 0 { '-' } else { '+' };
        format!("{}{}e{}{:02}", sign, m, esign, exp.abs())
    }
}

/// A string in the form of a Python repr, for example '6' or "it's".
pub fn py_repr_str(s: &str) -> String {
    let quote = if s.contains('\'') && !s.contains('"') { '"' } else { '\'' };
    let mut out = String::new();
    out.push(quote);
    for c in s.chars() {
        let code = c as u32;
        if c == quote || c == '\\' {
            out.push('\\');
            out.push(c);
        } else if c == '\n' {
            out.push_str("\\n");
        } else if c == '\r' {
            out.push_str("\\r");
        } else if c == '\t' {
            out.push_str("\\t");
        } else if code < 0x20 || code == 0x7f {
            out.push_str(&format!("\\x{:02x}", code));
        } else {
            out.push(c);
        }
    }
    out.push(quote);
    out
}

/// Python repr of an optional string: None when there is no value.
pub fn py_repr_opt(s: &Option<String>) -> String {
    match s {
        Some(v) => py_repr_str(v),
        None => "None".to_string(),
    }
}
