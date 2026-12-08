//! Line tokenizer for SigmaOS-basic.
//!
//! BASIC is line-oriented: each source line lexes independently into a
//! token stream. Numbers, "strings", identifiers (variables, keywords,
//! function names — matched case-insensitively by the parser), and
//! operator punctuation.

/// A lexical token.
#[derive(Debug, Clone, PartialEq)]
pub enum Tok {
    /// Numeric literal.
    Num(f64),
    /// String literal contents (quotes stripped).
    Str(String),
    /// Bare word — keyword, variable, or function name.
    Ident(String),
    /// Operator or punctuation.
    Op(&'static str),
}

/// Errors produced while lexing a line.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum LexError {
    #[error("unterminated string literal")]
    UnterminatedString,
    #[error("unexpected character: {0}")]
    BadChar(char),
}

/// Lex one physical line into tokens. Empty/whitespace-only input
/// yields an empty vector (the parser treats it as a no-op line).
pub fn lex_line(line: &str) -> Result<Vec<Tok>, LexError> {
    let b = line.as_bytes();
    let mut i = 0;
    let mut out = Vec::new();
    while i < b.len() {
        let c = b[i] as char;
        match c {
            ' ' | '\t' | '\r' => i += 1,
            '0'..='9' | '.' => {
                let start = i;
                let mut seen_dot = false;
                while i < b.len() {
                    let d = b[i] as char;
                    if d.is_ascii_digit() {
                        i += 1;
                    } else if d == '.' && !seen_dot {
                        seen_dot = true;
                        i += 1;
                    } else {
                        break;
                    }
                }
                // exponent
                if i < b.len() && (b[i] as char).eq_ignore_ascii_case(&'e') {
                    let mut j = i + 1;
                    if j < b.len() && (b[j] as char) == '-'
                        || (j < b.len() && (b[j] as char) == '+')
                    {
                        j += 1;
                    }
                    if j < b.len() && (b[j] as char).is_ascii_digit() {
                        i = j;
                        while i < b.len() && (b[i] as char).is_ascii_digit() {
                            i += 1;
                        }
                    }
                }
                let text = &line[start..i];
                out.push(Tok::Num(
                    text.parse::<f64>()
                        .map_err(|_| LexError::BadChar(text.chars().next().unwrap()))?,
                ));
            }
            '"' => {
                i += 1;
                let mut s = String::new();
                loop {
                    if i >= b.len() {
                        return Err(LexError::UnterminatedString);
                    }
                    if b[i] == b'"' {
                        i += 1;
                        break;
                    }
                    s.push(b[i] as char);
                    i += 1;
                }
                out.push(Tok::Str(s));
            }
            'A'..='Z' | 'a'..='z' | '_' => {
                let start = i;
                while i < b.len() {
                    let d = b[i] as char;
                    if d.is_ascii_alphanumeric() || d == '_' || d == '%' || d == '$' {
                        i += 1;
                    } else {
                        break;
                    }
                }
                out.push(Tok::Ident(line[start..i].to_uppercase()));
            }
            '+' | '-' | '*' | '/' | '^' | '(' | ')' | ',' | ';' | ':' => {
                out.push(Tok::Op(match c {
                    '+' => "+",
                    '-' => "-",
                    '*' => "*",
                    '/' => "/",
                    '^' => "^",
                    '(' => "(",
                    ')' => ")",
                    ',' => ",",
                    ';' => ";",
                    ':' => ":",
                    _ => unreachable!(),
                }));
                i += 1;
            }
            '=' => {
                out.push(Tok::Op("="));
                i += 1;
            }
            '<' => {
                if i + 1 < b.len() && b[i + 1] == b'>' {
                    out.push(Tok::Op("<>"));
                    i += 2;
                } else if i + 1 < b.len() && b[i + 1] == b'=' {
                    out.push(Tok::Op("<="));
                    i += 2;
                } else {
                    out.push(Tok::Op("<"));
                    i += 1;
                }
            }
            '>' => {
                if i + 1 < b.len() && b[i + 1] == b'=' {
                    out.push(Tok::Op(">="));
                    i += 2;
                } else {
                    out.push(Tok::Op(">"));
                    i += 1;
                }
            }
            _ => return Err(LexError::BadChar(c)),
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_and_idents_aaa() {
        // Arrange + Act
        let t = lex_line("LET X1 = 42.5").unwrap();
        // Assert
        assert_eq!(t[0], Tok::Ident("LET".into()));
        assert_eq!(t[1], Tok::Ident("X1".into()));
        assert_eq!(t[2], Tok::Op("="));
        assert_eq!(t[3], Tok::Num(42.5));
    }

    #[test]
    fn strings_and_operators_aaa() {
        // Arrange + Act
        let t = lex_line(r#"PRINT "HI", 1 <> 2 <= 3"#).unwrap();
        // Assert
        assert!(t.contains(&Tok::Str("HI".into())));
        assert!(t.contains(&Tok::Op("<>")));
        assert!(t.contains(&Tok::Op("<=")));
    }

    #[test]
    fn unterminated_string_fails_aaa() {
        // Arrange + Act + Assert
        assert_eq!(lex_line("PRINT \"oops"), Err(LexError::UnterminatedString));
    }

    #[test]
    fn bad_char_fails_aaa() {
        // Arrange + Act + Assert
        assert!(matches!(lex_line("PRINT @"), Err(LexError::BadChar('@'))));
    }
}
