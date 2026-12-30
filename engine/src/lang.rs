//! Language detection and one small lexer shared by every feature.
//!
//! The lexer only answers one question: is this byte code, comment or string?
//! That is enough to stop the audit from flagging text inside comments, and to
//! find unbalanced brackets, without needing a full parser per language.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    C, Cpp, Rust, Go, JavaScript, Jsx, TypeScript, Tsx, Python, Java, CSharp,
    Kotlin, Swift, Php, Ruby, Shell, Sql, Html, Css, Json, Yaml, Toml, Markdown, Text,
}
use Lang::*;

impl Lang {
    pub fn from_path(path: &str) -> Option<Lang> {
        let name = path.rsplit(['/', '\\']).next().unwrap_or(path);
        if name == "Dockerfile" || name == "Makefile" {
            return Some(Text);
        }
        let ext = name.rsplit_once('.')?.1.to_ascii_lowercase();
        Some(match ext.as_str() {
            "c" | "h" => C,
            "cc" | "cpp" | "cxx" | "c++" | "hpp" | "hh" | "hxx" | "ipp" => Cpp,
            "rs" => Rust,
            "go" => Go,
            "js" | "mjs" | "cjs" => JavaScript,
            "jsx" => Jsx,
            "ts" | "mts" | "cts" => TypeScript,
            "tsx" => Tsx,
            "py" | "pyi" => Python,
            "java" => Java,
            "cs" => CSharp,
            "kt" | "kts" => Kotlin,
            "swift" => Swift,
            "php" => Php,
            "rb" => Ruby,
            "sh" | "bash" => Shell,
            "sql" => Sql,
            "html" | "htm" | "vue" | "svelte" => Html,
            "css" | "scss" | "less" => Css,
            "json" => Json,
            "yml" | "yaml" => Yaml,
            "toml" => Toml,
            "md" | "mdx" => Markdown,
            "txt" | "env" | "ini" | "cfg" | "conf" | "properties" => Text,
            _ => return None,
        })
    }

    pub fn name(self) -> &'static str {
        match self {
            C => "c", Cpp => "cpp", Rust => "rust", Go => "go", JavaScript => "javascript",
            Jsx => "jsx", TypeScript => "typescript", Tsx => "tsx", Python => "python",
            Java => "java", CSharp => "csharp", Kotlin => "kotlin", Swift => "swift",
            Php => "php", Ruby => "ruby", Shell => "shell", Sql => "sql", Html => "html",
            Css => "css", Json => "json", Yaml => "yaml", Toml => "toml",
            Markdown => "markdown", Text => "text",
        }
    }

    pub fn is_js(self) -> bool {
        matches!(self, JavaScript | Jsx | TypeScript | Tsx)
    }

    /// A programming language, as opposed to data, markup or prose.
    pub fn is_code(self) -> bool {
        !matches!(self, Html | Css | Json | Yaml | Toml | Markdown | Text)
    }

    /// Languages where every bracket in code must be closed. JSX text, shell
    /// `case x)` and PHP's embedded HTML would all give false alarms.
    pub fn brackets_must_balance(self) -> bool {
        matches!(self, C | Cpp | Rust | Go | JavaScript | TypeScript | Python | Java | CSharp | Kotlin)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind { Code, Comment, Str }

pub struct Lexed {
    pub kinds: Vec<Kind>,
    /// Byte offset and description of a string or comment that never ends.
    pub unterminated: Option<(usize, &'static str)>,
}

impl Lexed {
    /// The code with letters of every language left in, for finding names. Lines stay the same.
    pub fn names(&self, src: &[u8]) -> String {
        let out: Vec<u8> = src.iter().zip(&self.kinds).map(|(&b, k)| if b == b'\n' || *k == Kind::Code { b } else { b' ' }).collect();
        String::from_utf8_lossy(&out).replace('\u{feff}', " ")
    }

    /// Source with everything except the wanted kinds blanked out. Offsets and
    /// line numbers stay identical to the original file.
    pub fn mask(&self, src: &[u8], keep: &[Kind]) -> String {
        let out: Vec<u8> = src.iter().zip(&self.kinds)
            .map(|(&b, k)| if b == b'\n' || (keep.contains(k) && b < 128) { b } else { b' ' })
            .collect();
        // Only ASCII bytes are ever emitted, so this cannot fail.
        String::from_utf8(out).unwrap_or_default()
    }
}

pub fn lex(src: &[u8], lang: Lang) -> Lexed {
    let n = src.len();
    let mut kinds = vec![Kind::Code; n];
    let mut unterminated = None;
    let slash = matches!(lang, C | Cpp | Rust | Go | JavaScript | Jsx | TypeScript | Tsx | Java | CSharp | Kotlin | Swift | Php | Css);
    let hash = matches!(lang, Python | Ruby | Shell | Yaml | Toml | Php | Text);
    let quotes = lang.is_code() || matches!(lang, Json | Yaml | Toml | Css);
    // Open `${` blocks inside template literals: brace depth of each.
    let mut templates: Vec<usize> = Vec::new();
    let mut i = 0;

    macro_rules! fill { ($a:expr, $b:expr, $k:expr) => {{ let e = ($b).min(n); kinds[$a..e].fill($k); e }}; }

    while i < n {
        let c = src[i];
        let rest = &src[i..];
        // ---- comments
        if (slash && lang != Css && rest.starts_with(b"//"))
            || (hash && c == b'#' && !(lang == Shell && i > 0 && !src[i - 1].is_ascii_whitespace()) && !(lang == Php && rest.starts_with(b"#[")))
            || (lang == Sql && rest.starts_with(b"--"))
        {
            let end = memchr(b'\n', src, i).unwrap_or(n);
            i = fill!(i, end, Kind::Comment);
            continue;
        }
        if (slash || lang == Sql) && rest.starts_with(b"/*") {
            let nested = matches!(lang, Rust | Swift | Kotlin);
            let (mut j, mut depth) = (i + 2, 1);
            while j < n && depth > 0 {
                if src[j..].starts_with(b"*/") { depth -= 1; j += 2; }
                else if nested && src[j..].starts_with(b"/*") { depth += 1; j += 2; }
                else { j += 1; }
            }
            if depth > 0 { unterminated.get_or_insert((i, "block comment is never closed")); }
            i = fill!(i, j, Kind::Comment);
            continue;
        }
        if !quotes { i += 1; continue; }
        // ---- raw and multi-line strings
        if lang == Python || lang == Kotlin || lang == Swift || lang == Java || lang == Toml {
            let q: Option<&[u8]> = if rest.starts_with(b"\"\"\"") { Some(b"\"\"\"") }
                else if (lang == Python || lang == Toml) && rest.starts_with(b"'''") { Some(b"'''") } else { None };
            if let Some(q) = q {
                let mut j = i + 3;
                while j < n && !src[j..].starts_with(q) { j += if src[j] == b'\\' { 2 } else { 1 }; }
                if j >= n { unterminated.get_or_insert((i, "triple-quoted string is never closed")); }
                i = fill!(i, j + 3, Kind::Str);
                continue;
            }
        }
        let prev_ident = i > 0 && (src[i - 1].is_ascii_alphanumeric() || src[i - 1] == b'_');
        if lang == Rust && (c == b'r' || rest.starts_with(b"br")) && !prev_ident {
            let mut j = i + if c == b'b' { 2 } else { 1 };
            let h0 = j;
            while j < n && src[j] == b'#' { j += 1; }
            let hashes = j - h0;
            if j < n && src[j] == b'"' {
                let mut close = vec![b'"'];
                close.resize(1 + hashes, b'#');
                let end = find(src, &close, j + 1);
                if end.is_none() { unterminated.get_or_insert((i, "raw string is never closed")); }
                i = fill!(i, end.map_or(n, |e| e + close.len()), Kind::Str);
                continue;
            }
        }
        if lang == Cpp && rest.starts_with(b"R\"") {
            if let Some(p) = memchr(b'(', src, i + 2).filter(|p| p - i <= 18) {
                let mut close = vec![b')'];
                close.extend_from_slice(&src[i + 2..p]);
                close.push(b'"');
                let end = find(src, &close, p);
                if end.is_none() { unterminated.get_or_insert((i, "raw string is never closed")); }
                i = fill!(i, end.map_or(n, |e| e + close.len()), Kind::Str);
                continue;
            }
        }
        if lang == Go && c == b'`' {
            let end = memchr(b'`', src, i + 1);
            if end.is_none() { unterminated.get_or_insert((i, "raw string is never closed")); }
            i = fill!(i, end.map_or(n, |e| e + 1), Kind::Str);
            continue;
        }
        // ---- JavaScript template literals, with real code inside ${ }
        if lang.is_js() {
            let resumes = if c == b'{' {
                if let Some(d) = templates.last_mut() { *d += 1; }
                false
            } else if c == b'}' {
                match templates.last_mut() {
                    Some(0) => { templates.pop(); true }
                    Some(d) => { *d -= 1; false }
                    None => false,
                }
            } else { false };
            if c == b'`' || resumes {
                let mut j = i + 1;
                let mut closed = false;
                while j < n {
                    match src[j] {
                        b'\\' => j += 2,
                        b'`' => { j += 1; closed = true; break; }
                        b'$' if src.get(j + 1) == Some(&b'{') => { templates.push(0); j += 2; closed = true; break; }
                        _ => j += 1,
                    }
                }
                if !closed { unterminated.get_or_insert((i, "template literal is never closed")); }
                i = fill!(i, j, Kind::Str);
                continue;
            }
            if c == b'/' && regex_may_start(src, i) {
                if let Some(e) = regex_end(src, i) { i = fill!(i, e, Kind::Str); continue; }
            }
        }
        // ---- ordinary quotes
        if c == b'"' || c == b'\'' {
            if c == b'\'' && lang == Rust {
                // 'a' is a char, 'a is a lifetime.
                let end = if src.get(i + 1) == Some(&b'\\') { memchr(b'\'', src, i + 3) }
                    else { (i + 2..(i + 6).min(n)).find(|&j| src[j] == b'\'').filter(|&j| j == i + 2 || src[i + 1] >= 128) };
                match end { Some(e) => { i = fill!(i, e + 1, Kind::Str); } None => i += 1 }
                continue;
            }
            // C++14 digit separators: 1'000'000
            if c == b'\'' && matches!(lang, C | Cpp) && i > 0 && src[i - 1].is_ascii_hexdigit()
                && src.get(i + 1).is_some_and(|b| b.is_ascii_hexdigit()) { i += 1; continue; }
            let multiline = matches!(lang, Rust | Php | Ruby | Shell | Sql | Yaml);
            let mut j = i + 1;
            let mut closed = false;
            while j < n {
                match src[j] {
                    b'\\' if !(lang == Shell && c == b'\'') && lang != Sql => {
                        j += if src[j + 1..].starts_with(b"\r\n") { 3 } else { 2 };
                    }
                    b'\n' if !multiline => break,
                    b if b == c => { j += 1; closed = true; break; }
                    _ => j += 1,
                }
            }
            if closed { i = fill!(i, j, Kind::Str); continue; }
            // An apostrophe in JSX text, prose or a preprocessor line is not an error.
            let line_start = src[..i].iter().rposition(|&b| b == b'\n').map_or(0, |p| p + 1);
            let preprocessor = matches!(lang, C | Cpp | CSharp) && src[line_start..i].iter().find(|b| !b.is_ascii_whitespace()) == Some(&b'#');
            if !preprocessor && matches!(lang, C | Cpp | Go | Rust | JavaScript | TypeScript | Python | Java | CSharp) {
                unterminated.get_or_insert((i, "string is never closed"));
            }
            i = if multiline { i + 1 } else { fill!(i, j.min(n), Kind::Str) };
            if matches!(lang, Jsx | Tsx) { kinds[i.min(n).saturating_sub(1)] = Kind::Code; }
            continue;
        }
        i += 1;
    }
    Lexed { kinds, unterminated }
}

fn regex_may_start(src: &[u8], i: usize) -> bool {
    let Some(p) = src[..i].iter().rposition(|b| !b.is_ascii_whitespace()) else { return true };
    if b"(,=:[!&|?;+-*%~^".contains(&src[p]) { return true; }
    if !src[p].is_ascii_alphabetic() { return false; }
    let s = src[..=p].iter().rposition(|b| !b.is_ascii_alphanumeric() && *b != b'_').map_or(0, |q| q + 1);
    matches!(&src[s..=p], b"return" | b"typeof" | b"case" | b"in" | b"of" | b"delete" | b"void")
}

fn regex_end(src: &[u8], i: usize) -> Option<usize> {
    let (mut j, mut class) = (i + 1, false);
    while j < src.len() {
        match src[j] {
            b'\\' => j += 1,
            b'\n' => return None,
            b'[' => class = true,
            b']' => class = false,
            b'/' if !class => return Some(j + 1),
            _ => {}
        }
        j += 1;
    }
    None
}

fn memchr(b: u8, src: &[u8], from: usize) -> Option<usize> {
    src.get(from..)?.iter().position(|&x| x == b).map(|p| p + from)
}
fn find(src: &[u8], pat: &[u8], from: usize) -> Option<usize> {
    src.get(from..)?.windows(pat.len()).position(|w| w == pat).map(|p| p + from)
}

/// First bracket problem in the file: (byte offset, message).
pub fn bracket_error(src: &[u8], lexed: &Lexed) -> Option<(usize, String)> {
    let mut stack: Vec<(u8, usize)> = Vec::new();
    for (i, &b) in src.iter().enumerate() {
        if lexed.kinds[i] != Kind::Code { continue; }
        let open = match b {
            b'(' | b'[' | b'{' => { stack.push((b, i)); continue; }
            b')' => b'(', b']' => b'[', b'}' => b'{',
            _ => continue,
        };
        match stack.pop() {
            Some((o, _)) if o == open => {}
            Some((o, at)) => return Some((i, format!("`{}` closes `{}` opened on line {}", b as char, o as char, line_of(src, at)))),
            None => return Some((i, format!("`{}` has no matching opening bracket", b as char))),
        }
    }
    stack.pop().map(|(o, at)| (at, format!("`{}` is never closed", o as char)))
}

pub fn line_of(src: &[u8], at: usize) -> usize {
    src[..at.min(src.len())].iter().filter(|&&b| b == b'\n').count() + 1
}

#[cfg(test)]
mod tests {
    use super::*;
    fn code(s: &str, l: Lang) -> String { lex(s.as_bytes(), l).mask(s.as_bytes(), &[Kind::Code]) }
    fn ok(s: &str, l: Lang) {
        let x = lex(s.as_bytes(), l);
        assert_eq!(x.unterminated, None, "{s}");
        assert_eq!(bracket_error(s.as_bytes(), &x), None, "{s}");
    }

    #[test] fn comments_and_strings_are_not_code() {
        assert!(!code("x = 1; // eval(a)", JavaScript).contains("eval"));
        assert!(!code("s := `eval(` + \"eval(\"", Go).contains("eval"));
        assert!(!code("# eval(\nx = '''eval('''", Python).contains("eval"));
        assert!(code("a /* x */ eval(b)", C).contains("eval"));
    }
    #[test] fn rust_lifetimes_chars_and_raw_strings() {
        ok("fn f<'a>(x: &'a str) -> char { let q = '\"'; let e = '\\''; let r = r#\"a \" { \"#; '{' }", Rust);
        ok("/* outer /* inner */ still */ fn f() {}", Rust);
        ok("let c = 'é';", Rust);
    }
    #[test] fn js_templates_and_regex() {
        ok("const a = `x ${ {b: `y ${1}`}.b } z`;", JavaScript);
        ok("const r = /[/{(]\\/\"/g; const d = a / b / c;", JavaScript);
        assert!(code("`a ${ eval(x) }`", JavaScript).contains("eval(x)"));
    }
    #[test] fn jsx_apostrophe_is_not_an_error() {
        let s = "const A = () => <p>Don't panic</p>;\nconst b = 1;";
        assert_eq!(lex(s.as_bytes(), Tsx).unterminated, None);
    }
    #[test] fn cpp_raw_strings_and_separators() {
        ok("auto s = R\"x(a \" ) { )x\"; int n = 1'000'000;", Cpp);
    }
    #[test] fn finds_unclosed_things() {
        let s = b"int main() {\n  foo(1;\n}\n";
        let (at, msg) = bracket_error(s, &lex(s, C)).unwrap();
        assert_eq!(line_of(s, at), 3);
        assert!(msg.contains("line 2"));
        assert!(lex(b"x := \"abc\ny := 1", Go).unterminated.is_some());
        assert!(lex(b"/* abc", C).unterminated.is_some());
    }
    #[test] fn never_panics_on_truncated_input() {
        for l in [C, Cpp, Rust, Go, JavaScript, Tsx, Python, Java, Php, Ruby, Shell, Sql, Yaml, Toml, Kotlin] {
            let s = "r#\"a\\ 'x\\ `a ${ b } \"\"\" ''' R\"( /* é \\\r\n / [ \" ' \\";
            for end in 0..=s.len() { lex(&s.as_bytes()[..end], l); }
        }
    }
}
