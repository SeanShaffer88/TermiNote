use pulldown_cmark::{
    CowStr, Event, Options, Parser, Tag, TagEnd, html,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MarkdownFormat {
    Bold,
    Italic,
    Strike,
    Code,
    Heading,
    Link,
    Quote,
    Checklist,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MarkdownEdit {
    pub text: String,
    pub start: usize,
    pub end: usize,
}

pub fn strip_list_markers(text: &str) -> String {
    text.lines()
        .map(strip_one_list_marker)
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn to_numbered_list(text: &str) -> String {
    let lines: Vec<&str> = text.split('\n').collect();
    let nonempty: Vec<&str> = lines
        .iter()
        .copied()
        .filter(|line| !line.trim().is_empty())
        .collect();
    if !nonempty.is_empty() && nonempty.iter().all(|line| has_number_marker(line)) {
        return strip_list_markers(text);
    }
    let mut number = 0;
    lines
        .iter()
        .map(|line| {
            let stripped = strip_one_list_marker(line);
            if !stripped.trim().is_empty() {
                number += 1;
                format!("{number}. {stripped}")
            } else if has_any_list_marker(line) {
                number += 1;
                format!("{number}.")
            } else {
                (*line).to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn to_bullet_list(text: &str) -> String {
    let lines: Vec<&str> = text.split('\n').collect();
    let nonempty: Vec<&str> = lines
        .iter()
        .copied()
        .filter(|line| !line.trim().is_empty())
        .collect();
    if !nonempty.is_empty() && nonempty.iter().all(|line| has_bullet_marker(line)) {
        return strip_list_markers(text);
    }
    lines
        .iter()
        .map(|line| {
            let stripped = strip_one_list_marker(line);
            if !stripped.trim().is_empty() {
                format!("• {stripped}")
            } else if has_any_list_marker(line) {
                "•".into()
            } else {
                (*line).to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn leading_marker_end(line: &str) -> Option<usize> {
    let trimmed = line.trim_start();
    let offset = line.len() - trimmed.len();
    if let Some(rest) = trimmed.strip_prefix('•') {
        if rest.chars().next().is_none_or(char::is_whitespace) {
            return Some(offset + 1 + rest.len() - rest.trim_start().len());
        }
    }
    if let Some(rest) = trimmed.strip_prefix('-').or_else(|| trimmed.strip_prefix('*')) {
        if rest.chars().next().is_none_or(char::is_whitespace) {
            return Some(offset + 1 + rest.len() - rest.trim_start().len());
        }
    }
    let digits = trimmed.chars().take_while(|ch| ch.is_ascii_digit()).count();
    if digits > 0 {
        let bytes = trimmed.as_bytes();
        if bytes.get(digits).is_some_and(|byte| *byte == b'.' || *byte == b')') {
            let after = digits + 1;
            if after == trimmed.len()
                || trimmed[after..]
                    .chars()
                    .next()
                    .is_some_and(char::is_whitespace)
            {
                let spaces = trimmed[after..].len() - trimmed[after..].trim_start().len();
                return Some(offset + after + spaces);
            }
        }
    }
    None
}

fn strip_one_list_marker(line: &str) -> String {
    match leading_marker_end(line) {
        Some(end) => line[end..].to_string(),
        None => line.to_string(),
    }
}

fn has_any_list_marker(line: &str) -> bool {
    leading_marker_end(line).is_some()
}

fn has_number_marker(line: &str) -> bool {
    let trimmed = line.trim_start();
    let digits = trimmed.chars().take_while(|ch| ch.is_ascii_digit()).count();
    digits > 0
        && trimmed
            .as_bytes()
            .get(digits)
            .is_some_and(|byte| *byte == b'.' || *byte == b')')
        && (digits + 1 == trimmed.len()
            || trimmed[digits + 1..].starts_with(char::is_whitespace))
}

fn has_bullet_marker(line: &str) -> bool {
    let trimmed = line.trim_start();
    ["•", "-", "*"].iter().any(|marker| {
        trimmed.strip_prefix(marker).is_some_and(|rest| {
            rest.is_empty() || rest.starts_with(char::is_whitespace)
        })
    })
}

pub fn apply_format(text: &str, start: usize, end: usize, format: MarkdownFormat) -> MarkdownEdit {
    let mut start = floor_char_boundary(text, start.min(text.len()));
    let mut end = floor_char_boundary(text, end.min(text.len()));
    if end < start {
        std::mem::swap(&mut start, &mut end);
    }
    match format {
        MarkdownFormat::Bold => wrap(text, start, end, "**"),
        MarkdownFormat::Italic => wrap(text, start, end, "*"),
        MarkdownFormat::Strike => wrap(text, start, end, "~~"),
        MarkdownFormat::Code => {
            let selected = &text[start..end];
            if selected.contains('\n') {
                let (line_start, line_end) = whole_lines(text, start, end);
                let selected = &text[line_start..line_end];
                let formatted = if selected.starts_with("```") {
                    selected
                        .strip_prefix("```")
                        .unwrap_or(selected)
                        .strip_suffix("```")
                        .unwrap_or(selected)
                        .trim_matches('\n')
                        .to_string()
                } else {
                    format!("```\n{selected}\n```")
                };
                replace_range(text, line_start, line_end, &formatted, line_start, line_start + formatted.len())
            } else {
                wrap(text, start, end, "`")
            }
        }
        MarkdownFormat::Link => {
            let selected = &text[start..end];
            if selected.starts_with('[') && selected.contains("](") && selected.ends_with(')') {
                let label = selected
                    .strip_prefix('[')
                    .and_then(|value| value.split_once("]("))
                    .map(|(label, _)| label)
                    .unwrap_or(selected);
                replace_range(text, start, end, label, start, start + label.len())
            } else {
                let linked = format!("[{selected}](url)");
                let url_start = start + selected.len() + 3;
                replace_range(text, start, end, &linked, url_start, url_start + 3)
            }
        }
        MarkdownFormat::Heading => cycle_heading(text, start, end),
        MarkdownFormat::Quote => line_prefix(text, start, end, |line| {
            line.strip_prefix("> ")
                .map(str::to_string)
                .unwrap_or_else(|| format!("> {line}"))
        }),
        MarkdownFormat::Checklist => line_prefix(text, start, end, |line| {
            if let Some(rest) = checklist_body(line) {
                return rest.to_string();
            }
            let stripped = strip_one_list_marker(line);
            if stripped.trim().is_empty() {
                stripped
            } else {
                format!("- [ ] {stripped}")
            }
        }),
    }
}

fn floor_char_boundary(text: &str, mut index: usize) -> usize {
    while !text.is_char_boundary(index) {
        index -= 1;
    }
    index
}

fn replace_range(
    text: &str,
    start: usize,
    end: usize,
    replacement: &str,
    selection_start: usize,
    selection_end: usize,
) -> MarkdownEdit {
    let mut result = String::with_capacity(text.len() + replacement.len());
    result.push_str(&text[..start]);
    result.push_str(replacement);
    result.push_str(&text[end..]);
    MarkdownEdit {
        text: result,
        start: selection_start,
        end: selection_end,
    }
}

fn wrap(text: &str, start: usize, end: usize, marker: &str) -> MarkdownEdit {
    let selected = &text[start..end];
    let marker_len = marker.len();
    if selected.len() >= marker_len * 2
        && selected.starts_with(marker)
        && selected.ends_with(marker)
    {
        let inner = &selected[marker_len..selected.len() - marker_len];
        return replace_range(text, start, end, inner, start, start + inner.len());
    }
    if start >= marker_len
        && end + marker_len <= text.len()
        && &text[start - marker_len..start] == marker
        && &text[end..end + marker_len] == marker
    {
        let mut result = text.to_string();
        result.replace_range(end..end + marker_len, "");
        result.replace_range(start - marker_len..start, "");
        return MarkdownEdit {
            text: result,
            start: start - marker_len,
            end: end - marker_len,
        };
    }
    let wrapped = format!("{marker}{selected}{marker}");
    let selection_start = if selected.is_empty() {
        start + marker_len
    } else {
        start
    };
    let selection_end = if selected.is_empty() {
        selection_start
    } else {
        start + wrapped.len()
    };
    replace_range(text, start, end, &wrapped, selection_start, selection_end)
}

fn whole_lines(text: &str, start: usize, end: usize) -> (usize, usize) {
    let line_start = text[..start].rfind('\n').map_or(0, |index| index + 1);
    let mut line_end = end;
    if line_end > line_start && text.as_bytes().get(line_end - 1) != Some(&b'\n') {
        line_end = text[line_end..]
            .find('\n')
            .map_or(text.len(), |offset| line_end + offset);
    }
    (line_start, line_end)
}

fn line_prefix(
    text: &str,
    start: usize,
    end: usize,
    toggle: impl Fn(&str) -> String,
) -> MarkdownEdit {
    let (line_start, line_end) = whole_lines(text, start, end);
    let formatted = text[line_start..line_end]
        .split('\n')
        .map(|line| {
            if line.trim().is_empty() {
                line.to_string()
            } else {
                toggle(line)
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    let end = line_start + formatted.len();
    replace_range(text, line_start, line_end, &formatted, line_start, end)
}

fn checklist_body(line: &str) -> Option<&str> {
    let trimmed = line.trim_start();
    for marker in ["- [ ] ", "- [x] ", "- [X] ", "* [ ] ", "* [x] ", "* [X] "] {
        if let Some(body) = trimmed.strip_prefix(marker) {
            return Some(body);
        }
    }
    None
}

fn cycle_heading(text: &str, start: usize, end: usize) -> MarkdownEdit {
    let (line_start, line_end) = whole_lines(text, start, end);
    let segment = &text[line_start..line_end];
    let current = segment
        .lines()
        .find(|line| !line.trim().is_empty())
        .map(|line| {
            let trimmed = line.trim_start();
            trimmed.chars().take_while(|ch| *ch == '#').count()
        })
        .unwrap_or(0);
    let next = if current >= 3 { 0 } else { current + 1 };
    let prefix = "#".repeat(next);
    let formatted = segment
        .split('\n')
        .map(|line| {
            if line.trim().is_empty() {
                return line.to_string();
            }
            let trimmed = line.trim_start();
            let hashes = trimmed.chars().take_while(|ch| *ch == '#').count();
            let body = if hashes > 0 && trimmed.as_bytes().get(hashes) == Some(&b' ') {
                &trimmed[hashes + 1..]
            } else {
                line
            };
            if next == 0 {
                body.to_string()
            } else {
                format!("{prefix} {body}")
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    let new_end = line_start + formatted.len();
    replace_range(text, line_start, line_end, &formatted, line_start, new_end)
}

pub fn markdown_html(text: &str) -> String {
    let options = Options::ENABLE_TABLES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_FOOTNOTES;
    let parser = highlight_code(Parser::new_ext(text, options).map(|event| match event {
        Event::Start(Tag::Image { .. }) => {
            Event::Html(CowStr::from("<span class=\"img\">[Image: "))
        }
        Event::End(TagEnd::Image) => Event::Html(CowStr::from("]</span>")),
        Event::Start(Tag::Link {
            link_type,
            dest_url,
            title,
            id,
        }) if !safe_link(&dest_url) => Event::Start(Tag::Link {
            link_type,
            dest_url: CowStr::from("#"),
            title,
            id,
        }),
        Event::Html(value) | Event::InlineHtml(value) => Event::Text(value),
        other => other,
    }));
    let mut output = String::new();
    html::push_html(&mut output, parser);
    apply_wiki_links_html(&mut output);
    output
}

/// Replace `[[target]]` occurrences with wiki-link spans in the final HTML,
/// skipping code blocks and anything inside tags (text is already escaped).
fn apply_wiki_links_html(output: &mut String) {
    let original = std::mem::take(output);
    let bytes = original.as_bytes();
    let mut result = String::with_capacity(original.len());
    let mut index = 0;
    let mut in_tag = false;
    let mut in_pre = false;
    while index < bytes.len() {
        let rest = &original[index..];
        if rest.starts_with('<') {
            in_tag = true;
            if rest.starts_with("<pre") {
                in_pre = true;
            }
            result.push('<');
            index += 1;
            continue;
        }
        if in_tag {
            if rest.starts_with('>') {
                in_tag = false;
            }
            result.push(rest.as_bytes()[0] as char);
            index += 1;
            continue;
        }
        if in_pre {
            if rest.starts_with("</pre>") {
                in_pre = false;
                result.push_str("</pre>");
                index += 6;
            } else {
                result.push_str(&char_at(&original, index));
                index += char_len(bytes[index]);
            }
            continue;
        }
        if rest.starts_with("[[") {
            if let Some(end) = rest[2..].find("]]") {
                let target = rest[2..2 + end].trim();
                if !target.is_empty() {
                    result.push_str(&format!(
                        "<span class=\"wiki-link\" title=\"Linked note: {}\">{}</span>",
                        target, target
                    ));
                    index += 2 + end + 2;
                    continue;
                }
            }
        }
        result.push_str(&char_at(&original, index));
        index += char_len(bytes[index]);
    }
    *output = result;
}

fn char_at(text: &str, index: usize) -> String {
    text[index..]
        .chars()
        .next()
        .map(String::from)
        .unwrap_or_default()
}

fn char_len(first_byte: u8) -> usize {
    match first_byte {
        0x00..=0x7F => 1,
        0xC0..=0xDF => 2,
        0xE0..=0xEF => 3,
        _ => 4,
    }
}


fn html_escape_inline(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

const KEYWORDS_RUST: &[&str] = &[
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum",
    "extern", "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move",
    "mut", "pub", "ref", "return", "self", "Self", "static", "struct", "super", "trait", "true",
    "type", "unsafe", "use", "where", "while",
];
const KEYWORDS_JS: &[&str] = &[
    "async", "await", "break", "case", "catch", "class", "const", "continue", "default",
    "delete", "do", "else", "export", "extends", "false", "finally", "for", "function", "if",
    "import", "in", "instanceof", "let", "new", "null", "of", "return", "static", "super",
    "switch", "this", "throw", "true", "try", "typeof", "undefined", "var", "void", "while",
    "yield",
];
const KEYWORDS_PY: &[&str] = &[
    "and", "as", "assert", "async", "await", "break", "class", "continue", "def", "del", "elif",
    "else", "except", "False", "finally", "for", "from", "global", "if", "import", "in", "is",
    "lambda", "None", "nonlocal", "not", "or", "pass", "raise", "return", "True", "try",
    "while", "with", "yield",
];
const KEYWORDS_SH: &[&str] = &[
    "case", "do", "done", "elif", "else", "esac", "fi", "for", "function", "if", "in", "return",
    "then", "until", "while",
];

fn keywords_for(language: &str) -> &'static [&'static str] {
    match language {
        "rust" | "rs" => KEYWORDS_RUST,
        "javascript" | "js" | "typescript" | "ts" | "json" => KEYWORDS_JS,
        "python" | "py" => KEYWORDS_PY,
        "bash" | "sh" | "shell" | "console" => KEYWORDS_SH,
        _ => &[],
    }
}

fn comment_marker(language: &str) -> &'static str {
    match language {
        "python" | "py" | "bash" | "sh" | "shell" | "yaml" | "yml" | "toml" | "ini" | "ruby"
        | "rb" | "perl" | "r" => "#",
        "sql" | "lua" | "haskell" | "hs" => "--",
        _ => "//",
    }
}

/// Tokenize one line into (class, text) spans for highlighting.
fn highlight_line(line: &str, language: &str) -> Vec<(&'static str, String)> {
    let mut spans = Vec::new();
    let keywords = keywords_for(language);
    let comment = comment_marker(language);
    let bytes = line.as_bytes();
    let mut index = 0;
    let mut plain_start = 0;
    let classify = |word: &str| -> Option<&'static str> {
        if keywords.contains(&word) {
            Some("tok-kw")
        } else if word.parse::<f64>().is_ok() && word.chars().next().is_some_and(|c| c.is_ascii_digit()) {
            Some("tok-num")
        } else {
            None
        }
    };
    while index < line.len() {
        let rest = &line[index..];
        if rest.starts_with(comment) {
            if plain_start < index {
                spans.push(("", line[plain_start..index].to_string()));
            }
            spans.push(("tok-com", rest.to_string()));
            return spans;
        }
        let quote = rest.as_bytes()[0];
        if quote == b'"' || quote == b'\'' {
            let closing = rest[1..]
                .find(quote as char)
                .map(|position| index + 1 + position + 1)
                .unwrap_or(line.len());
            if plain_start < index {
                spans.push(("", line[plain_start..index].to_string()));
            }
            spans.push(("tok-str", line[index..closing.min(line.len())].to_string()));
            index = closing;
            plain_start = index;
            continue;
        }
        if quote.is_ascii_alphabetic() || quote == b'_' {
            let mut end = index;
            while end < bytes.len() && (bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_') {
                end += 1;
            }
            if let Some(class) = classify(&line[index..end]) {
                if plain_start < index {
                    spans.push(("", line[plain_start..index].to_string()));
                }
                spans.push((class, line[index..end].to_string()));
                index = end;
                plain_start = index;
                continue;
            }
            index = end;
            continue;
        }
        if quote.is_ascii_digit() {
            let mut end = index;
            while end < bytes.len()
                && (bytes[end].is_ascii_alphanumeric()
                    || bytes[end] == b'.'
                    || bytes[end] == b'_'
                    || bytes[end] == b'x')
            {
                end += 1;
            }
            if let Some(class) = classify(&line[index..end]) {
                if plain_start < index {
                    spans.push(("", line[plain_start..index].to_string()));
                }
                spans.push((class, line[index..end].to_string()));
                index = end;
                plain_start = index;
                continue;
            }
            index = end;
            continue;
        }
        index += 1;
    }
    if plain_start < line.len() {
        spans.push(("", line[plain_start..].to_string()));
    }
    spans
}

fn highlighted_block(language: &str, code: &str) -> String {
    let mut out = String::from("<pre><code");
    if !language.is_empty() {
        out.push_str(&format!(" class=\"language-{}\"", html_escape_inline(language)));
    }
    out.push('>');
    for line in code.strip_suffix('\n').unwrap_or(code).split('\n') {
        for (class, text) in highlight_line(line, language) {
            if class.is_empty() {
                out.push_str(&html_escape_inline(&text));
            } else {
                out.push_str(&format!(
                    "<span class=\"{}\">{}</span>",
                    class,
                    html_escape_inline(&text)
                ));
            }
        }
        out.push('\n');
    }
    out.push_str("</code></pre>");
    out
}

fn highlight_code<'a, I>(events: I) -> impl Iterator<Item = Event<'a>>
where
    I: Iterator<Item = Event<'a>>,
{
    use pulldown_cmark::CodeBlockKind;
    let mut out = Vec::new();
    let mut buffer: Option<(String, String)> = None;
    for event in events {
        match event {
            Event::Start(Tag::CodeBlock(kind)) => {
                let language = match kind {
                    CodeBlockKind::Fenced(info) => info
                        .split_whitespace()
                        .next()
                        .unwrap_or("")
                        .to_lowercase(),
                    CodeBlockKind::Indented => String::new(),
                };
                buffer = Some((language, String::new()));
            }
            Event::Text(text) if buffer.is_some() => {
                if let Some((_, code)) = buffer.as_mut() {
                    code.push_str(&text);
                }
            }
            Event::End(TagEnd::CodeBlock) => {
                if let Some((language, code)) = buffer.take() {
                    out.push(Event::Html(CowStr::from(highlighted_block(
                        &language,
                        &code,
                    ))));
                }
            }
            other => out.push(other),
        }
    }
    out.into_iter()
}

fn safe_link(raw: &str) -> bool {
    let Some((scheme, rest)) = raw.split_once(':') else {
        return false;
    };
    match scheme.to_ascii_lowercase().as_str() {
        "http" | "https" => {
            rest.starts_with("//")
                && !rest[2..].split('/').next().unwrap_or("").is_empty()
                && !rest[2..].split('/').next().unwrap_or("").contains('@')
        }
        "mailto" => !rest.trim().is_empty(),
        _ => false,
    }
}

pub fn render_markdown_plain(text: &str) -> String {
    let options = Options::ENABLE_TABLES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_FOOTNOTES;
    let mut output = String::new();
    let mut list_numbers = Vec::<Option<u64>>::new();
    let mut pending_break = false;
    for event in Parser::new_ext(text, options) {
        match event {
            Event::Start(Tag::Paragraph) | Event::End(TagEnd::Paragraph) => pending_break = true,
            Event::Start(Tag::Heading { level, .. }) => {
                if !output.is_empty() && !output.ends_with('\n') {
                    output.push('\n');
                }
                output.push_str(&"#".repeat(level as usize));
                output.push(' ');
            }
            Event::End(TagEnd::Heading(_)) => output.push('\n'),
            Event::Start(Tag::List(start)) => list_numbers.push(start),
            Event::End(TagEnd::List(_)) => {
                list_numbers.pop();
                output.push('\n');
            }
            Event::Start(Tag::Item) => {
                if let Some(Some(number)) = list_numbers.last_mut() {
                    output.push_str(&format!("{number}. "));
                    *number = number.saturating_add(1);
                } else {
                    output.push_str("• ");
                }
            }
            Event::End(TagEnd::Item) => output.push('\n'),
            Event::TaskListMarker(checked) => {
                output.push_str(if checked { "[x] " } else { "[ ] " })
            }
            Event::Start(Tag::BlockQuote(_)) => output.push_str("> "),
            Event::End(TagEnd::BlockQuote(_)) => output.push('\n'),
            Event::Start(Tag::CodeBlock(_)) => {
                if !output.is_empty() && !output.ends_with('\n') {
                    output.push('\n');
                }
            }
            Event::End(TagEnd::CodeBlock) => output.push('\n'),
            Event::Start(Tag::Image { .. }) => output.push_str("[Image: "),
            Event::End(TagEnd::Image) => output.push(']'),
            Event::Text(value) | Event::Code(value) => {
                if pending_break && !output.is_empty() && !output.ends_with('\n') {
                    output.push('\n');
                }
                pending_break = false;
                output.push_str(&value);
            }
            Event::SoftBreak | Event::HardBreak => output.push('\n'),
            Event::Rule => output.push_str("---\n"),
            _ => {}
        }
    }
    output.trim_end_matches('\n').to_string()
}

pub fn note_to_html(title: &str, body: &str) -> String {
    let safe_title = title
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;");
    format!(
        "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\">\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\
         <title>{safe_title}</title><style>\
         body{{background:#0A0D0B;color:#C9ECD4;font-family:Consolas,\"Courier New\",monospace;\
         max-width:760px;margin:2em auto;padding:0 1em;line-height:1.6}}\
         a{{color:#3FD98A}}code{{background:#1B241E;color:#4EE494;padding:0 .3em}}\
         pre{{background:#141B16;padding:1em;overflow:auto}}pre code{{background:none;padding:0}}\
         blockquote{{border-left:3px solid #01A25E;margin-left:0;padding-left:1em;color:#C9ECD4}}\
         table{{border-collapse:collapse}}td,th{{border:1px solid #26332B;padding:.3em .7em}}\
         th{{background:#1B241E}}hr{{border:0;border-top:1px solid #37473C}}\
         .img{{color:#3FD98A}}</style></head><body><h1>{safe_title}</h1>{}</body></html>",
        markdown_html(body)
    )
}

pub fn insert_toc(text: &str) -> String {
    let mut headings = Vec::new();
    let mut in_code = false;
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            in_code = !in_code;
            continue;
        }
        if in_code {
            continue;
        }
        let trimmed = line.trim_start();
        let level = trimmed.chars().take_while(|ch| *ch == '#').count();
        if (1..=6).contains(&level) && trimmed.as_bytes().get(level) == Some(&b' ') {
            let title = trimmed[level + 1..].trim().to_string();
            if !title.is_empty() {
                headings.push((level, title));
            }
        }
    }
    if headings.is_empty() {
        return text.to_string();
    }
    let toc = headings
        .iter()
        .map(|(level, title)| {
            format!(
                "{}- [{}](#{})",
                "  ".repeat(level - 1),
                title,
                anchor(title)
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    let block = format!("<!-- TOC -->\n{toc}\n<!-- /TOC -->");
    if let Some(start) = text.find("<!-- TOC -->")
        && let Some(end) = text[start..].find("<!-- /TOC -->")
    {
        let end = start + end + "<!-- /TOC -->".len();
        return format!("{}{}{}", &text[..start], block, &text[end..]);
    }
    format!("{block}\n\n{text}")
}

fn anchor(value: &str) -> String {
    let mut slug = String::new();
    let mut needs_dash = false;
    for ch in value.to_lowercase().chars() {
        if ch.is_ascii_alphanumeric() {
            if needs_dash && !slug.is_empty() {
                slug.push('-');
            }
            slug.push(ch);
            needs_dash = false;
        } else if ch.is_ascii_whitespace() || ch == '-' {
            needs_dash = true;
        }
    }
    slug
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wiki_links_render_as_spans_and_escape_html() {
        let html = markdown_html("see [[Rust tips]] and [[<b>x&y]]");
        assert!(html.contains(
            "<span class=\"wiki-link\" title=\"Linked note: Rust tips\">Rust tips</span>"
        ));
        assert!(html.contains("&lt;b&gt;x&amp;y"));
        assert!(!html.contains("[[Rust tips]]"));
    }

    #[test]
    fn code_blocks_highlight_and_escape() {
        let html = markdown_html("```rust\nlet answer = 42; // done\n\"str\"\n```");
        assert!(html.contains("<pre><code class=\"language-rust\">"));
        assert!(html.contains("<span class=\"tok-kw\">let</span>"));
        assert!(html.contains("<span class=\"tok-num\">42</span>"));
        assert!(html.contains("<span class=\"tok-com\">// done</span>"));
        assert!(html.contains("<span class=\"tok-str\">&quot;str&quot;</span>"));
        let evil = markdown_html("```\n<script>alert(1)</script>\n```");
        assert!(!evil.contains("<script>"));
        assert!(evil.contains("&lt;script&gt;"));
    }

    #[test]
    fn markdown_formatting_toggles_and_preserves_selection() {
        let bold = apply_format("hello world", 6, 11, MarkdownFormat::Bold);
        assert_eq!(bold.text, "hello **world**");
        assert_eq!(&bold.text[bold.start..bold.end], "**world**");
        let plain = apply_format(&bold.text, 6, 15, MarkdownFormat::Bold);
        assert_eq!(plain.text, "hello world");
    }

    #[test]
    fn lists_toggle_back_to_plain_text() {
        assert_eq!(to_numbered_list("One\n\nTwo"), "1. One\n\n2. Two");
        assert_eq!(to_numbered_list("1. One\n2. Two"), "One\nTwo");
        assert_eq!(to_bullet_list("One\nTwo"), "• One\n• Two");
        assert_eq!(strip_list_markers("- One\n2. Two"), "One\nTwo");
    }

    #[test]
    fn preview_escapes_raw_html_and_does_not_load_remote_images() {
        let html = markdown_html("<script>alert(1)</script>\n\n![alt](https://example.com/a.png)");
        assert!(!html.contains("<script>"));
        assert!(html.contains("&lt;script&gt;"));
        assert!(html.contains("[Image: alt]"));
        assert!(!html.contains("<img"));
    }

    #[test]
    fn toc_rebuilds_existing_block() {
        let body = "<!-- TOC -->\nold\n<!-- /TOC -->\n\n# One\n## Two";
        let result = insert_toc(body);
        assert!(result.contains("- [One](#one)"));
        assert!(result.contains("  - [Two](#two)"));
        assert!(!result.contains("\nold\n"));
    }
}
