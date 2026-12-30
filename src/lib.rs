//! Highlighting, structure view and folding for FlatBuffers schemas in OpenIDEA.

use openidea_plugin::syntax::{Fold, Highlight, Symbol, SymbolKind, SyntaxProvider, Token, bracket_folds};
use openidea_plugin::{Error, Invocation, Plugin, register_plugin};
use std::ops::Range;

#[derive(Default)]
struct FlatBuffers;

impl Plugin for FlatBuffers {
    fn run_command(&mut self, id: &str, _: &Invocation, _: Option<&str>) -> Result<Option<String>, Error> {
        Err(Error::NotFound(id.into()))
    }
}

const KEYWORDS: &[&str] = &[
    "attribute", "enum", "file_extension", "file_identifier", "include", "namespace",
    "native_include", "root_type", "rpc_service", "struct", "table", "union",
];
const BUILTINS: &[&str] = &[
    "bool", "byte", "ubyte", "short", "ushort", "int", "uint", "long", "ulong", "float", "double",
    "int8", "uint8", "int16", "uint16", "int32", "uint32", "int64", "uint64", "float32",
    "float64", "string",
];
const CONSTANTS: &[&str] = &["true", "false", "null", "nan", "inf", "infinity"];

fn lex(text: &str) -> Vec<Token> {
    let b = text.as_bytes();
    let is_ident = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    // Primer byte significativo a partir de `i`.
    let next = |mut i: usize| {
        while i < b.len() && b[i].is_ascii_whitespace() {
            i += 1;
        }
        b.get(i).copied()
    };
    let mut out: Vec<Token> = Vec::new();
    let mut push = |range: Range<usize>, kind| out.push(Token { range, kind });
    let mut i = 0;
    // Contexto: palabra clave pendiente de nombre, bloque rpc y paréntesis.
    let mut pending: Option<&str> = None;
    let mut in_rpc = false;
    let mut params = false; // dentro de Metodo( ... )
    let mut meta = false; // dentro de ( atributos )
    let mut method = false;

    while i < b.len() {
        let c = b[i];
        let start = i;
        if b[i..].starts_with(b"//") {
            while i < b.len() && b[i] != b'\n' {
                i += 1;
            }
            let doc = b[start..].starts_with(b"///");
            push(start..i, if doc { Highlight::DocComment } else { Highlight::Comment });
        } else if b[i..].starts_with(b"/*") {
            i = text[i + 2..].find("*/").map_or(b.len(), |p| i + p + 4);
            push(start..i, Highlight::Comment);
        } else if c == b'"' {
            i += 1;
            while i < b.len() && b[i] != b'"' && b[i] != b'\n' {
                i += if b[i] == b'\\' { 2 } else { 1 };
            }
            i = (i + 1).min(b.len());
            while !text.is_char_boundary(i) {
                i += 1;
            }
            push(start..i, Highlight::String);
        } else if c.is_ascii_digit()
            || ((c == b'-' || c == b'+' || c == b'.') && b.get(i + 1).is_some_and(u8::is_ascii_digit))
        {
            i += 1;
            while i < b.len()
                && (is_ident(b[i]) || b[i] == b'.' || (matches!(b[i], b'+' | b'-') && matches!(b[i - 1], b'e' | b'E')))
            {
                i += 1;
            }
            push(start..i, Highlight::Number);
        } else if c.is_ascii_alphabetic() || c == b'_' {
            while i < b.len() && (is_ident(b[i]) || b[i] == b'.') {
                i += 1;
            }
            let word = &text[start..i];
            let kind = if let Some(kw) = pending.take() {
                match kw {
                    "namespace" => Highlight::Namespace,
                    _ => Highlight::Type,
                }
            } else if meta && !matches!(word, "true" | "false") {
                Highlight::Attribute
            } else if next(i) == Some(b':') {
                Highlight::Property
            } else if KEYWORDS.contains(&word) {
                if matches!(word, "namespace" | "table" | "struct" | "enum" | "union" | "rpc_service" | "root_type") {
                    pending = Some(word);
                }
                in_rpc |= word == "rpc_service";
                Highlight::Keyword
            } else if BUILTINS.contains(&word) {
                Highlight::Builtin
            } else if CONSTANTS.contains(&word) {
                Highlight::Constant
            } else if in_rpc && !params && next(i) == Some(b'(') && !text[..start].trim_end().ends_with(':') {
                method = true;
                Highlight::Function
            } else if next(i) == Some(b'=') {
                Highlight::Constant
            } else {
                Highlight::Type
            };
            push(start..i, kind);
        } else {
            match c {
                b'(' if method => (params, method) = (true, false),
                b'(' => meta = true,
                b')' => (params, meta) = (false, false),
                b'}' => in_rpc = false,
                _ => {}
            }
            // Avanza un carácter completo (puede ser UTF-8 multibyte).
            i += text[i..].chars().next().map_or(1, char::len_utf8);
        }
    }
    out
}

/// Declaraciones de primer nivel para la vista de estructura.
fn symbols(text: &str) -> Vec<Symbol> {
    let tokens: Vec<Token> = lex(text)
        .into_iter()
        .filter(|t| !matches!(t.kind, Highlight::Comment | Highlight::DocComment))
        .collect();
    let mut out = Vec::new();
    for pair in tokens.windows(2) {
        let (kw, name) = (&pair[0], &pair[1]);
        let kind = match (kw.kind, &text[kw.range.clone()]) {
            (Highlight::Keyword, "table") => SymbolKind::Class,
            (Highlight::Keyword, "struct") => SymbolKind::Struct,
            (Highlight::Keyword, "enum" | "union") => SymbolKind::Enum,
            (Highlight::Keyword, "rpc_service") => SymbolKind::Interface,
            _ => continue,
        };
        // Fin de la declaración: la primera '}' posterior al nombre.
        let end = text[name.range.end..].find('}').map_or(text.len(), |p| name.range.end + p + 1);
        out.push(Symbol {
            name: text[name.range.clone()].to_string(),
            detail: Some(text[kw.range.clone()].to_string()),
            kind,
            range: kw.range.start..end,
            name_range: name.range.clone(),
            parent: None,
        });
    }
    out
}

impl SyntaxProvider for FlatBuffers {
    fn highlights(&mut self, _language: &str, text: &str) -> Vec<Token> {
        lex(text)
    }

    fn outline(&mut self, _language: &str, text: &str) -> Vec<Symbol> {
        symbols(text)
    }

    fn folding(&mut self, _language: &str, text: &str) -> Vec<Fold> {
        let skip: Vec<Range<usize>> = lex(text)
            .into_iter()
            .filter(|t| matches!(t.kind, Highlight::Comment | Highlight::DocComment | Highlight::String))
            .map(|t| t.range)
            .collect();
        bracket_folds(text, b'{', b'}', &skip)
    }
}

register_plugin!(FlatBuffers, syntax);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resalta_un_esquema() {
        let text = "namespace a.b; // ñ\ntable Orden (original_order) { id: ulong (key); p: double = 1.5; s: Lado = Buy; }\nrpc_service S { Enviar(Orden):Orden (streaming: \"none\"); }\n/* sin cerrar ñ";
        let tokens = lex(text);
        for t in &tokens {
            println!("{:?} {}", t.kind, &text[t.range.clone()]);
        }
        assert!(tokens.windows(2).all(|w| w[0].range.end <= w[1].range.start));
        assert_eq!(symbols(text).len(), 2);
        for raro in ["\"ñ", "\"\\ñ", "/*", "- . +", "€"] {
            assert!(lex(raro).iter().all(|t| raro.get(t.range.clone()).is_some()));
        }
    }
}
