//! Texto comum × link × código (com linguagem provável).
//! Regras simples e determinísticas; a tabela de testes é a especificação.

use crate::model::Kind;

pub fn classify(text: &str) -> (Kind, Option<String>) {
    let t = text.trim();
    if is_link(t) {
        return (Kind::Link, None);
    }
    match detect_code(t) {
        Some(lang) => (Kind::Code, (!lang.is_empty()).then(|| lang.to_string())),
        None => (Kind::Text, None),
    }
}

/// Um endereço só, sem espaços: `http(s)://host...` ou `www.host...`.
pub fn is_link(t: &str) -> bool {
    if t.is_empty() || t.len() > 2048 || t.chars().any(char::is_whitespace) {
        return false;
    }
    let lower = t.to_ascii_lowercase();
    let rest = if let Some(r) = lower.strip_prefix("https://") {
        r
    } else if let Some(r) = lower.strip_prefix("http://") {
        r
    } else if lower.starts_with("www.") {
        lower.as_str()
    } else {
        return false;
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host = host.rsplit('@').next().unwrap_or(host);
    let name = host.split(':').next().unwrap_or("");
    name == "localhost" || (name.contains('.') && !name.starts_with('.') && !name.ends_with('.'))
}

/// `Some(linguagem)` quando parece código; linguagem vazia quando não dá para saber qual.
pub fn detect_code(t: &str) -> Option<&'static str> {
    if t.is_empty() {
        return None;
    }
    if looks_like_json(t) {
        return Some("json");
    }
    let lines: Vec<&str> = t.lines().filter(|l| !l.trim().is_empty()).collect();
    if lines.len() == 1 {
        return single_line(lines[0].trim());
    }
    let signals = lines.iter().filter(|l| line_signal(l)).count();
    let lang = guess_language(t);
    if (signals >= 2 && signals * 10 >= lines.len() * 4) || (lang.is_some() && signals >= 1) {
        Some(lang.unwrap_or(""))
    } else {
        None
    }
}

const CLI: &[&str] = &[
    "git", "npm", "npx", "pnpm", "yarn", "cargo", "rustup", "rustc", "python", "python3", "py",
    "pip", "pip3", "uv", "node", "deno", "bun", "docker", "kubectl", "dotnet", "mvn", "gradle",
    "curl", "wget", "ssh", "scp", "sudo", "apt", "apt-get", "brew", "winget", "choco", "scoop",
    "cd", "ls", "mkdir", "grep", "rg",
];

const VERBS: &[&str] = &[
    "Get",
    "Set",
    "New",
    "Remove",
    "Add",
    "Invoke",
    "Start",
    "Stop",
    "Write",
    "Import",
    "Export",
    "Test",
    "Select",
    "Where",
    "ForEach",
    "Out",
    "Copy",
    "Move",
    "Rename",
    "Clear",
    "Restart",
    "Enable",
    "Disable",
    "Install",
    "Uninstall",
    "Update",
];

const TOKENS: &[&str] = &[
    "=>", "->", "::", "==", "!=", "&&", "||", "+=", "</", "/>", "#include", "fn ", "def ",
    "return ", "import ", "${",
];

fn looks_like_json(t: &str) -> bool {
    let object = t.starts_with('{') && t.ends_with('}');
    let array = t.starts_with('[') && t.ends_with(']');
    (object || array) && t.len() > 2 && serde_json::from_str::<serde_json::Value>(t).is_ok()
}

fn line_signal(line: &str) -> bool {
    let body = line.trim();
    let indented = line.starts_with("    ") || line.starts_with('\t');
    let ends = [";", "{", "}", "):", ");", "],", "})"]
        .iter()
        .any(|e| body.ends_with(e));
    indented || ends || TOKENS.iter().any(|tok| body.contains(tok))
}

fn single_line(l: &str) -> Option<&'static str> {
    let mut words = l.split_whitespace();
    let first = words.next().unwrap_or("");
    let more = words.next().is_some();
    if l.starts_with("$ ") || (more && CLI.contains(&first)) {
        return Some("shell");
    }
    if is_cmdlet(first) {
        return Some("powershell");
    }
    if is_sql(l) {
        return Some("sql");
    }
    if is_python_import(l) {
        return Some("python");
    }
    if l.starts_with("import ") && (l.contains(" from '") || l.contains(" from \"")) {
        return Some("javascript");
    }
    if l.starts_with('<') && l.ends_with('>') && (l.contains("</") || l.contains("/>")) {
        return Some("html");
    }
    let ends_like_code = l.ends_with(';') || l.ends_with('{') || l.ends_with('}');
    if (ends_like_code && (l.contains('(') || l.contains('='))) || is_call_chain(l) {
        return Some(guess_language(l).unwrap_or(""));
    }
    None
}

fn is_cmdlet(word: &str) -> bool {
    match word.split_once('-') {
        Some((verb, noun)) => {
            VERBS.contains(&verb) && noun.chars().next().is_some_and(|c| c.is_ascii_uppercase())
        }
        None => false,
    }
}

fn is_sql(l: &str) -> bool {
    let u = l.trim_start().to_ascii_uppercase();
    (u.starts_with("SELECT ") && u.contains(" FROM "))
        || (u.starts_with("INSERT INTO ") && (u.contains("VALUES") || u.contains("SELECT ")))
        || (u.starts_with("UPDATE ") && u.contains(" SET ") && u.contains('='))
        || u.starts_with("DELETE FROM ")
        || u.starts_with("CREATE TABLE ")
        || u.starts_with("ALTER TABLE ")
}

fn is_python_import(l: &str) -> bool {
    let ident = |s: &str| {
        !s.is_empty()
            && s.chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.')
    };
    if let Some(rest) = l.strip_prefix("import ") {
        return rest.split(',').all(|p| ident(p.trim()));
    }
    if let Some(rest) = l.strip_prefix("from ") {
        return rest
            .split_once(" import ")
            .is_some_and(|(m, _)| ident(m.trim()));
    }
    false
}

/// `objeto.metodo(...)`: identificadores com ponto colados no parêntese.
fn is_call_chain(l: &str) -> bool {
    let Some(open) = l.find('(') else {
        return false;
    };
    let head = &l[..open];
    let ends = l.ends_with(')') || l.ends_with(");");
    ends && head.contains('.')
        && !head.starts_with('.')
        && head
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.' || c == '$')
}

pub fn guess_language(t: &str) -> Option<&'static str> {
    let has = |s: &str| t.contains(s);
    let first = t.trim_start();
    let first_line = first.lines().next().unwrap_or("");
    if first.starts_with('<') && (has("</") || has("/>")) {
        return Some("html");
    }
    if has("fn ")
        && (has("let ")
            || has("->")
            || has("::")
            || has("pub ")
            || has("impl ")
            || has("println!")
            || has("fn main("))
    {
        return Some("rust");
    }
    if has("interface ") || has(": string") || has(": number") || has("export type ") {
        return Some("typescript");
    }
    if (has("def ") && has(":"))
        || has("elif ")
        || has("self.")
        || is_python_import(first_line)
        || (has("print(") && !has(";"))
    {
        return Some("python");
    }
    if has("using System") || has("namespace ") || (has("public class ") && has(";")) {
        return Some("csharp");
    }
    if has("System.out.") || has("public static void main") {
        return Some("java");
    }
    if has("package main") || (has("func ") && has(":=")) {
        return Some("go");
    }
    if has("$env:") || has("Write-Host") || has("Get-ChildItem") || has("param(") {
        return Some("powershell");
    }
    if is_sql(&first.replace(['\n', '\r'], " ")) {
        return Some("sql");
    }
    if first.starts_with("#!/") || has("\necho ") || has("sudo ") || has("export PATH") {
        return Some("shell");
    }
    if has("const ")
        || has("let ")
        || has("=>")
        || has("function ")
        || has("console.log")
        || has("require(")
    {
        return Some("javascript");
    }
    if has("{") && has("}") && has(": ") && has(";") && !has("(") {
        return Some("css");
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn case(input: &str, kind: Kind, lang: Option<&str>) {
        assert_eq!(
            classify(input),
            (kind, lang.map(String::from)),
            "entrada: {input:?}"
        );
    }

    #[test]
    fn exemplos_reais() {
        case(
            "Reunião remarcada para quinta às 15h. Levar o contrato.",
            Kind::Text,
            None,
        );
        case(
            "https://github.com/tauri-apps/tauri/issues/1234",
            Kind::Link,
            None,
        );
        case("  www.google.com/maps  \n", Kind::Link, None);
        case("http://localhost:1420/", Kind::Link, None);
        case("https://exemplo.com com texto", Kind::Text, None);
        case("cargo build --release", Kind::Code, Some("shell"));
        case("git status", Kind::Code, Some("shell"));
        case("Get-ChildItem -Recurse", Kind::Code, Some("powershell"));
        case(
            "SELECT id, nome FROM clientes WHERE ativo = 1;",
            Kind::Code,
            Some("sql"),
        );
        case(r#"{"a": 1, "b": [1, 2]}"#, Kind::Code, Some("json"));
        case(
            "fn main() {\n    println!(\"oi\");\n}",
            Kind::Code,
            Some("rust"),
        );
        case(
            "def soma(a, b):\n    return a + b",
            Kind::Code,
            Some("python"),
        );
        case(
            "const x = await fetch(url);\nconsole.log(x);",
            Kind::Code,
            Some("javascript"),
        );
        case("import os", Kind::Code, Some("python"));
        case("console.log(valor)", Kind::Code, Some("javascript"));
        case("<div class=\"nota\">oi</div>", Kind::Code, Some("html"));
    }

    #[test]
    fn prosa_nao_vira_codigo() {
        case(
            "Lista de compras:\n- arroz\n- feijão\n- café",
            Kind::Text,
            None,
        );
        case(
            "Oi, tudo bem?\nTe mando o arquivo amanhã.\nAbraço",
            Kind::Text,
            None,
        );
        case("Rua das Flores, 123 - Centro, São Paulo", Kind::Text, None);
        case("1 + 1 = 2", Kind::Text, None);
        case("Ver a seção 3.2 (prazos).", Kind::Text, None);
        case("cat", Kind::Text, None);
    }
}
