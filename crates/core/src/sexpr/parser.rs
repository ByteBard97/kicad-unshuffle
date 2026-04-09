use super::SExpr;
use anyhow::{bail, Result};

/// Parse a KiCad S-expression file.
/// Most KiCad files have a single top-level list, but .kicad_dru files
/// have multiple top-level expressions. In that case, we wrap them in
/// a synthetic root list.
pub fn parse(input: &str) -> Result<SExpr> {
    let tokens = tokenize(input)?;
    let mut pos = 0;
    let first = parse_expr(&tokens, &mut pos)?;

    // Check if there are more expressions after the first
    let mut extras = Vec::new();
    loop {
        while pos < tokens.len() {
            if let Token::Whitespace = tokens[pos] {
                pos += 1;
            } else {
                break;
            }
        }
        if pos >= tokens.len() {
            break;
        }
        extras.push(parse_expr(&tokens, &mut pos)?);
    }

    if extras.is_empty() {
        Ok(first)
    } else {
        // Multiple top-level expressions: wrap in synthetic root
        let mut children = vec![SExpr::Atom {
            value: "__kicad_dru_root".to_string(),
            quoted: false,
        }];
        children.push(first);
        children.extend(extras);
        Ok(SExpr::List(children))
    }
}

#[derive(Debug, Clone)]
enum Token {
    Open,
    Close,
    Atom(String),
    QuotedString(String),
    Whitespace,
}

fn tokenize(input: &str) -> Result<Vec<Token>> {
    let mut tokens = Vec::new();
    let bytes = input.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        match bytes[i] {
            b'(' => { tokens.push(Token::Open); i += 1; }
            b')' => { tokens.push(Token::Close); i += 1; }
            b'"' => {
                i += 1;
                let mut s = String::new();
                while i < bytes.len() {
                    match bytes[i] {
                        b'\\' if i + 1 < bytes.len() => {
                            s.push(bytes[i] as char);
                            s.push(bytes[i + 1] as char);
                            i += 2;
                        }
                        b'"' => { i += 1; break; }
                        _ => {
                            let remaining = &input[i..];
                            let ch = remaining.chars().next().unwrap();
                            s.push(ch);
                            i += ch.len_utf8();
                        }
                    }
                }
                tokens.push(Token::QuotedString(s));
            }
            b' ' | b'\t' | b'\n' | b'\r' => {
                while i < bytes.len() && matches!(bytes[i], b' ' | b'\t' | b'\n' | b'\r') {
                    i += 1;
                }
                tokens.push(Token::Whitespace);
            }
            _ => {
                let start = i;
                while i < bytes.len()
                    && !matches!(bytes[i], b' ' | b'\t' | b'\n' | b'\r' | b'(' | b')' | b'"')
                {
                    i += 1;
                }
                tokens.push(Token::Atom(input[start..i].to_string()));
            }
        }
    }
    Ok(tokens)
}

fn parse_expr(tokens: &[Token], pos: &mut usize) -> Result<SExpr> {
    while *pos < tokens.len() {
        if let Token::Whitespace = tokens[*pos] { *pos += 1; } else { break; }
    }
    if *pos >= tokens.len() {
        bail!("unexpected end of input");
    }
    match &tokens[*pos] {
        Token::Open => {
            *pos += 1;
            let mut children = Vec::new();
            loop {
                while *pos < tokens.len() {
                    if let Token::Whitespace = tokens[*pos] { *pos += 1; } else { break; }
                }
                if *pos >= tokens.len() {
                    bail!("unexpected end of input — unclosed parenthesis");
                }
                if let Token::Close = tokens[*pos] { *pos += 1; break; }
                children.push(parse_expr(tokens, pos)?);
            }
            Ok(SExpr::List(children))
        }
        Token::Atom(s) => {
            let value = s.clone();
            *pos += 1;
            Ok(SExpr::Atom { value, quoted: false })
        }
        Token::QuotedString(s) => {
            let value = s.clone();
            *pos += 1;
            Ok(SExpr::Atom { value, quoted: true })
        }
        Token::Close => bail!("unexpected ')'"),
        Token::Whitespace => unreachable!(),
    }
}
