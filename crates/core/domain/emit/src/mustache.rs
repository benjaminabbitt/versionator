//! A strict Mustache renderer.
//!
//! Variables (`{{name}}`, and its spellings `{{{name}}}` and `{{&name}}`; all
//! render the value as it is, with no HTML escaping), sections (`{{#name}}`), inverted sections
//! (`{{^name}}`), comments, delimiter changes, dotted names and the standalone
//! line rule of the Mustache spec. Partials are refused. Unlike the Go build's
//! renderer a name the context does not hold is an error, not an empty string.

use std::collections::BTreeMap;

use crate::Error;

/// What a name can hold.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Value {
    Text(String),
    Bool(bool),
    List(Vec<Value>),
    Map(BTreeMap<String, Value>),
}

impl Value {
    /// Whether a section over it renders: not an empty text, `false`, an
    /// empty list or an empty group.
    fn is_truthy(&self) -> bool {
        match self {
            Value::Text(text) => !text.is_empty(),
            Value::Bool(flag) => *flag,
            Value::List(items) => !items.is_empty(),
            Value::Map(entries) => !entries.is_empty(),
        }
    }
}

/// The names a template may use, and the old names that stand for them.
#[derive(Clone, Default, Debug)]
pub struct Context {
    vars: BTreeMap<String, Value>,
    aliases: &'static [(&'static str, &'static str)],
}

impl Context {
    pub fn new() -> Context {
        Context::default()
    }

    /// `old` names, each standing for a current name, that a template may
    /// still use (and is told it should not).
    pub fn with_aliases(mut self, aliases: &'static [(&'static str, &'static str)]) -> Context {
        self.aliases = aliases;
        self
    }

    pub fn set(&mut self, name: &str, value: Value) {
        self.vars.insert(name.to_string(), value);
    }

    pub fn set_text(&mut self, name: &str, text: impl Into<String>) {
        self.set(name, Value::Text(text.into()));
    }

    /// Every name with its text, by name; a group's names dotted after its
    /// own, a flag as `true` or `false`; lists have no text and are left out.
    pub fn entries(&self) -> Vec<(String, String)> {
        fn walk(prefix: &str, value: &Value, out: &mut Vec<(String, String)>) {
            match value {
                Value::Text(text) => out.push((prefix.to_string(), text.clone())),
                Value::Bool(flag) => out.push((prefix.to_string(), flag.to_string())),
                Value::Map(entries) => {
                    for (name, inner) in entries {
                        walk(&format!("{prefix}.{name}"), inner, out);
                    }
                }
                Value::List(_) => {}
            }
        }
        let mut out = Vec::new();
        for (name, value) in &self.vars {
            walk(name, value, &mut out);
        }
        out
    }
}

/// An old name a template used, and the name that replaces it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Deprecated {
    pub old: String,
    pub new: String,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Rendered {
    pub text: String,
    /// Each old name used, once, in the order first used.
    pub deprecated: Vec<Deprecated>,
}

#[derive(Clone, Debug)]
enum Node {
    Text(String),
    Variable {
        name: String,
        line: usize,
    },
    Section {
        name: String,
        inverted: bool,
        nodes: Vec<Node>,
        line: usize,
    },
}

/// A parsed template.
#[derive(Clone, Debug)]
pub struct Template {
    nodes: Vec<Node>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    Comment,
    Section,
    Inverted,
    Close,
    Delimiters,
    Variable,
    Unescaped,
}

impl Kind {
    /// A tag that, alone on its line, takes the line with it.
    fn is_standalone(self) -> bool {
        !matches!(self, Kind::Variable | Kind::Unescaped)
    }
}

enum Token {
    Text {
        start: usize,
        end: usize,
    },
    Tag {
        kind: Kind,
        name: String,
        line: usize,
    },
}

fn line_of(source: &str, at: usize) -> usize {
    1 + source[..at].matches('\n').count()
}

/// The tokens of `source`, and which bytes of it standalone tags remove.
fn tokenize(source: &str) -> Result<(Vec<Token>, Vec<bool>), Error> {
    let mut open = "{{".to_string();
    let mut close = "}}".to_string();
    let mut tokens = Vec::new();
    let mut removed = vec![false; source.len()];
    let mut at = 0;
    let mut text_start = 0;
    while let Some(found) = source[at..].find(&open) {
        let start = at + found;
        let line = line_of(source, start);
        tokens.push(Token::Text {
            start: text_start,
            end: start,
        });
        let after_open = start + open.len();
        let triple = open == "{{" && source[after_open..].starts_with('{');
        let (content, end) = if triple {
            let from = after_open + 1;
            let stop = source[from..]
                .find("}}}")
                .ok_or(Error::UnclosedTag { line })?;
            (format!("&{}", &source[from..from + stop]), from + stop + 3)
        } else {
            let stop = source[after_open..]
                .find(&close)
                .ok_or(Error::UnclosedTag { line })?;
            (
                source[after_open..after_open + stop].to_string(),
                after_open + stop + close.len(),
            )
        };
        let (kind, name) = classify(&content);
        match kind {
            Kind::Delimiters => {
                let (new_open, new_close) =
                    delimiters(&content).ok_or(Error::InvalidDelimiters { line })?;
                open = new_open;
                close = new_close;
            }
            Kind::Comment => {}
            _ if name.is_empty() => return Err(Error::EmptyTag { line }),
            _ => {}
        }
        if let Some(partial) = content.strip_prefix('>') {
            return Err(Error::PartialsUnsupported {
                name: partial.trim().to_string(),
                line,
            });
        }
        if kind.is_standalone() {
            mark_standalone(source, start, end, &mut removed);
        }
        tokens.push(Token::Tag { kind, name, line });
        at = end;
        text_start = end;
    }
    tokens.push(Token::Text {
        start: text_start,
        end: source.len(),
    });
    Ok((tokens, removed))
}

fn classify(content: &str) -> (Kind, String) {
    let rest = || content[1..].trim().to_string();
    match content.chars().next() {
        Some('!') => (Kind::Comment, String::new()),
        Some('#') => (Kind::Section, rest()),
        Some('^') => (Kind::Inverted, rest()),
        Some('/') => (Kind::Close, rest()),
        Some('>') => (Kind::Variable, rest()),
        Some('=') => (Kind::Delimiters, String::new()),
        Some('&') => (Kind::Unescaped, rest()),
        _ => (Kind::Variable, content.trim().to_string()),
    }
}

/// `=open close=`: two words without equals signs.
fn delimiters(content: &str) -> Option<(String, String)> {
    let inner = content.strip_prefix('=')?.strip_suffix('=')?;
    let mut words = inner.split_whitespace();
    let (open, close) = (words.next()?, words.next()?);
    (words.next().is_none() && !open.contains('=') && !close.contains('='))
        .then(|| (open.to_string(), close.to_string()))
}

/// Marks for removal the blanks before a tag and the blanks and newline after
/// it, when the tag is alone on its line.
fn mark_standalone(source: &str, start: usize, end: usize, removed: &mut [bool]) {
    let line_start = source[..start].rfind('\n').map_or(0, |at| at + 1);
    let blank_before = source[line_start..start]
        .chars()
        .all(|c| c == ' ' || c == '\t');
    let rest = &source[end..];
    let line_len = rest.find('\n');
    let head = &rest[..line_len.unwrap_or(rest.len())];
    let blank_after = head.chars().all(|c| c == ' ' || c == '\t' || c == '\r');
    if blank_before && blank_after {
        let after_end = line_len.map_or(source.len(), |len| end + len + 1);
        removed[line_start..start].fill(true);
        removed[end..after_end].fill(true);
    }
}

impl Template {
    pub fn parse(source: &str) -> Result<Template, Error> {
        let (tokens, removed) = tokenize(source)?;
        let mut stack: Vec<(String, bool, usize, Vec<Node>)> = Vec::new();
        let mut current: Vec<Node> = Vec::new();
        for token in tokens {
            match token {
                Token::Text { start, end } => {
                    let text: String = source[start..end]
                        .char_indices()
                        .filter(|(offset, _)| !removed[start + offset])
                        .map(|(_, c)| c)
                        .collect();
                    if !text.is_empty() {
                        current.push(Node::Text(text));
                    }
                }
                Token::Tag { kind, name, line } => match kind {
                    Kind::Comment | Kind::Delimiters => {}
                    Kind::Variable | Kind::Unescaped => {
                        current.push(Node::Variable { name, line });
                    }
                    Kind::Section | Kind::Inverted => {
                        stack.push((
                            name,
                            kind == Kind::Inverted,
                            line,
                            std::mem::take(&mut current),
                        ));
                    }
                    Kind::Close => {
                        let Some((open, inverted, open_line, outer)) = stack.pop() else {
                            return Err(Error::UnexpectedClose { name, line });
                        };
                        if open != name {
                            return Err(Error::MismatchedClose {
                                expected: open,
                                found: name,
                                line,
                            });
                        }
                        let nodes = std::mem::replace(&mut current, outer);
                        current.push(Node::Section {
                            name,
                            inverted,
                            nodes,
                            line: open_line,
                        });
                    }
                },
            }
        }
        if let Some((name, _, line, _)) = stack.pop() {
            return Err(Error::UnclosedSection { name, line });
        }
        Ok(Template { nodes: current })
    }

    pub fn render(&self, context: &Context) -> Result<Rendered, Error> {
        let mut renderer = Renderer {
            root: context,
            scope: Vec::new(),
            out: String::new(),
            deprecated: Vec::new(),
        };
        renderer.nodes(&self.nodes)?;
        Ok(Rendered {
            text: renderer.out,
            deprecated: renderer.deprecated,
        })
    }
}

struct Renderer<'a> {
    root: &'a Context,
    scope: Vec<&'a Value>,
    out: String,
    deprecated: Vec<Deprecated>,
}

impl<'a> Renderer<'a> {
    fn nodes(&mut self, nodes: &'a [Node]) -> Result<(), Error> {
        nodes.iter().try_for_each(|node| self.node(node))
    }

    fn node(&mut self, node: &'a Node) -> Result<(), Error> {
        match node {
            Node::Text(text) => self.out.push_str(text),
            Node::Variable { name, line } => {
                let value = self.lookup(name, *line)?;
                let text = match value {
                    Value::Text(text) => text.clone(),
                    Value::Bool(flag) => flag.to_string(),
                    Value::List(_) | Value::Map(_) => {
                        return Err(Error::NotText {
                            name: name.clone(),
                            line: *line,
                        })
                    }
                };
                self.out.push_str(&text);
            }
            Node::Section {
                name,
                inverted,
                nodes,
                line,
            } => {
                let value = self.lookup(name, *line)?;
                if *inverted {
                    if !value.is_truthy() {
                        self.nodes(nodes)?;
                    }
                } else if value.is_truthy() {
                    let items: Vec<&'a Value> = match value {
                        Value::List(items) => items.iter().collect(),
                        other => vec![other],
                    };
                    for item in items {
                        self.scope.push(item);
                        let result = self.nodes(nodes);
                        self.scope.pop();
                        result?;
                    }
                }
            }
        }
        Ok(())
    }

    /// The value of `name`: the innermost group holding its first part, else
    /// the context; an old name through its alias.
    fn lookup(&mut self, name: &str, line: usize) -> Result<&'a Value, Error> {
        if name == "." {
            return self
                .scope
                .last()
                .copied()
                .ok_or_else(|| unknown(name, line));
        }
        if let Some(value) = self.find(name) {
            return Ok(value);
        }
        let alias = self
            .root
            .aliases
            .iter()
            .find(|(old, _)| *old == name)
            .map(|(_, new)| *new);
        match alias.and_then(|new| self.find(new).map(|value| (new, value))) {
            Some((new, value)) => {
                let deprecated = Deprecated {
                    old: name.to_string(),
                    new: new.to_string(),
                };
                if !self.deprecated.contains(&deprecated) {
                    self.deprecated.push(deprecated);
                }
                Ok(value)
            }
            None => Err(unknown(name, line)),
        }
    }

    fn find(&self, name: &str) -> Option<&'a Value> {
        let mut parts = name.split('.');
        let first = parts.next()?;
        let scoped = self.scope.iter().rev().find_map(|value| match value {
            Value::Map(entries) => entries.get(first),
            _ => None,
        });
        let mut value = scoped.or_else(|| self.root.vars.get(first))?;
        for part in parts {
            value = match value {
                Value::Map(entries) => entries.get(part)?,
                _ => return None,
            };
        }
        Some(value)
    }
}

fn unknown(name: &str, line: usize) -> Error {
    Error::UnknownVariable {
        name: name.to_string(),
        line,
    }
}

#[cfg(test)]
#[path = "mustache.test.rs"]
mod tests;
