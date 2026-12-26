//! Character-level Rust source stripper for static guardrail scanning.
//!
//! Removes comments (`//`, nested `/* ... */`), normal/byte/c-strings (`"..."`), raw strings
//! (`r#"..."#` with arbitrary `#` count), and character literals (`'a'`, `'\''`) while preserving
//! newlines so downstream scans cannot be bypassed by quotes inside comments or multi-hash raw
//! strings.

/// Returns `src` with Rust comments, string literals, and char literals replaced by spaces
/// (preserving `\n` line boundaries).
pub fn strip_comments_and_literals(src: &str) -> String {
    let bytes = src.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(len);
    let mut i = 0;

    while i < len {
        match bytes[i] {
            b'/' if i + 1 < len && bytes[i + 1] == b'/' => {
                i = skip_line_comment(bytes, i + 2, &mut out);
            }
            b'/' if i + 1 < len && bytes[i + 1] == b'*' => {
                i = skip_block_comment(bytes, i + 2, &mut out);
            }
            b'r' | b'b' | b'c' => {
                if let Some(next) = try_skip_prefixed_string(bytes, i, &mut out) {
                    i = next;
                } else {
                    push_char(src, &mut i, &mut out);
                }
            }
            b'"' => {
                i = skip_quoted_string(bytes, i + 1, &mut out);
            }
            b'\'' => {
                if let Some(next) = try_skip_char_literal(bytes, i, &mut out) {
                    i = next;
                } else {
                    out.push('\'');
                    i += 1;
                }
            }
            _ => push_char(src, &mut i, &mut out),
        }
    }

    out
}

fn push_char(src: &str, idx: &mut usize, out: &mut String) {
    if let Some(ch) = src[*idx..].chars().next() {
        out.push(ch);
        *idx += ch.len_utf8();
    } else {
        *idx = src.len();
    }
}

fn skip_line_comment(bytes: &[u8], mut i: usize, out: &mut String) -> usize {
    out.push(' ');
    while i < bytes.len() && bytes[i] != b'\n' {
        i += 1;
    }
    i
}

fn skip_block_comment(bytes: &[u8], mut i: usize, out: &mut String) -> usize {
    let mut depth: usize = 1;
    out.push(' ');
    while i < bytes.len() && depth > 0 {
        if bytes[i] == b'\n' {
            out.push('\n');
            i += 1;
        } else if i + 1 < bytes.len() && bytes[i] == b'/' && bytes[i + 1] == b'*' {
            depth += 1;
            i += 2;
        } else if i + 1 < bytes.len() && bytes[i] == b'*' && bytes[i + 1] == b'/' {
            depth -= 1;
            i += 2;
        } else {
            i += 1;
        }
    }
    i
}

fn try_skip_prefixed_string(bytes: &[u8], start: usize, out: &mut String) -> Option<usize> {
    if start > 0 && is_ident_continue(bytes[start - 1]) {
        return None;
    }

    let len = bytes.len();
    let mut cursor = start;

    // Optional `b` or `c` prefix before `"` or `r`
    if (bytes[cursor] == b'b' || bytes[cursor] == b'c') && cursor + 1 < len {
        if bytes[cursor + 1] == b'"' {
            return Some(skip_quoted_string(bytes, cursor + 2, out));
        }
        if bytes[cursor + 1] == b'r' {
            cursor += 1;
        } else {
            return None;
        }
    }

    if bytes[cursor] != b'r' {
        return None;
    }

    let mut hashes = 0usize;
    let mut j = cursor + 1;
    while j < len && bytes[j] == b'#' {
        hashes += 1;
        j += 1;
    }

    if j < len && bytes[j] == b'"' {
        return Some(skip_raw_string(bytes, j + 1, hashes, out));
    }

    None
}

fn skip_quoted_string(bytes: &[u8], mut i: usize, out: &mut String) -> usize {
    out.push(' ');
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => {
                if i + 1 < bytes.len() && bytes[i + 1] == b'\n' {
                    out.push('\n');
                }
                i = (i + 2).min(bytes.len());
            }
            b'"' => return i + 1,
            b'\n' => {
                out.push('\n');
                i += 1;
            }
            _ => i += 1,
        }
    }
    i
}

fn skip_raw_string(bytes: &[u8], mut i: usize, hashes: usize, out: &mut String) -> usize {
    out.push(' ');
    while i < bytes.len() {
        if bytes[i] == b'\n' {
            out.push('\n');
            i += 1;
            continue;
        }
        if bytes[i] == b'"' && has_n_hashes(bytes, i + 1, hashes) {
            return i + 1 + hashes;
        }
        i += 1;
    }
    i
}

fn has_n_hashes(bytes: &[u8], start: usize, count: usize) -> bool {
    if start + count > bytes.len() {
        return false;
    }
    bytes[start..start + count].iter().all(|&b| b == b'#')
}

fn try_skip_char_literal(bytes: &[u8], start: usize, out: &mut String) -> Option<usize> {
    let len = bytes.len();
    if start + 2 >= len {
        return None;
    }
    let next = bytes[start + 1];
    if next == b'\\' {
        let mut j = start + 2;
        while j < len && j < start + 12 {
            if bytes[j] == b'\'' {
                out.push(' ');
                return Some(j + 1);
            }
            if bytes[j] == b'\n' {
                return None;
            }
            j += 1;
        }
        return None;
    }
    // Single ASCII or UTF-8 char followed immediately by closing `'` (not a lifetime like `'a`).
    let rest = std::str::from_utf8(&bytes[start + 1..]).ok()?;
    let ch = rest.chars().next()?;
    let closing = start + 1 + ch.len_utf8();
    if closing < len && bytes[closing] == b'\'' && ch != '\n' {
        out.push(' ');
        return Some(closing + 1);
    }
    None
}

const fn is_ident_continue(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

#[cfg(test)]
mod tests {
    use super::strip_comments_and_literals;

    #[test]
    fn quote_inside_line_comment_does_not_hide_subsequent_code() {
        let src = "// don't hide \"this\ndocument::eval(\"alert(1)\");\n";
        let stripped = strip_comments_and_literals(src);
        assert!(stripped.contains("document::eval"));
    }

    #[test]
    fn strips_multi_hash_raw_strings_and_nested_block_comments() {
        let src = r####"
            /* outer /* inner "quote" */ still comment document::eval */
            const DOC: &str = r###"document::eval("x") chart::Root {}"###;
            let ok = 1;
        "####;
        let stripped = strip_comments_and_literals(src);
        assert!(!stripped.contains("document::eval"));
        assert!(!stripped.contains("chart::Root"));
        assert!(stripped.contains("let ok = 1;"));
    }

    #[test]
    fn does_not_confuse_lifetimes_with_char_literals() {
        let src = "fn f<'a>(x: &'a str) -> char { '\"' }\n";
        let stripped = strip_comments_and_literals(src);
        assert!(stripped.contains("fn f<'a>(x: &'a str)"));
    }
}
