use serde_json::{json, Value};

/// Deterministic arithmetic evaluator (`+`, `-`, `*`, `/`, parentheses) — zero shell or `eval`.
pub fn calc_eval(expr: &str) -> Result<Value, String> {
    let tokens = tokenize(expr)?;
    let mut pos = 0;
    let val = parse_expr(&tokens, &mut pos)?;
    if pos != tokens.len() {
        return Err("unexpected trailing tokens in expression".into());
    }
    if !val.is_finite() {
        return Err("non-finite arithmetic result".into());
    }
    Ok(json!({ "expression": expr, "result": val }))
}

#[derive(Debug, Clone)]
enum Tok {
    Num(f64),
    Op(char),
    LParen,
    RParen,
}

fn tokenize(expr: &str) -> Result<Vec<Tok>, String> {
    let mut out = Vec::new();
    let chars: Vec<char> = expr.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        if c.is_ascii_digit() || c == '.' {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                i += 1;
            }
            let num: f64 = chars[start..i]
                .iter()
                .collect::<String>()
                .parse()
                .map_err(|_| "invalid number literal".to_string())?;
            out.push(Tok::Num(num));
            continue;
        }
        match c {
            '+' | '-' | '*' | '/' => out.push(Tok::Op(c)),
            '(' => out.push(Tok::LParen),
            ')' => out.push(Tok::RParen),
            _ => return Err(format!("disallowed character in calc.eval: '{c}'")),
        }
        i += 1;
    }
    Ok(out)
}

fn parse_expr(toks: &[Tok], pos: &mut usize) -> Result<f64, String> {
    let mut left = parse_term(toks, pos)?;
    while let Some(Tok::Op(op @ ('+' | '-'))) = toks.get(*pos) {
        let op = *op;
        *pos += 1;
        let right = parse_term(toks, pos)?;
        left = if op == '+' { left + right } else { left - right };
    }
    Ok(left)
}

fn parse_term(toks: &[Tok], pos: &mut usize) -> Result<f64, String> {
    let mut left = parse_factor(toks, pos)?;
    while let Some(Tok::Op(op @ ('*' | '/'))) = toks.get(*pos) {
        let op = *op;
        *pos += 1;
        let right = parse_factor(toks, pos)?;
        if op == '/' && right == 0.0 {
            return Err("division by zero".into());
        }
        left = if op == '*' { left * right } else { left / right };
    }
    Ok(left)
}

fn parse_factor(toks: &[Tok], pos: &mut usize) -> Result<f64, String> {
    match toks.get(*pos) {
        Some(Tok::Num(n)) => {
            *pos += 1;
            Ok(*n)
        }
        Some(Tok::Op('-')) => {
            *pos += 1;
            Ok(-parse_factor(toks, pos)?)
        }
        Some(Tok::LParen) => {
            *pos += 1;
            let inner = parse_expr(toks, pos)?;
            if !matches!(toks.get(*pos), Some(Tok::RParen)) {
                return Err("unclosed parenthesis".into());
            }
            *pos += 1;
            Ok(inner)
        }
        _ => Err("invalid arithmetic syntax".into()),
    }
}
