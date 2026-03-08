use std::env;
use std::fmt;
use std::io::{self, Read};
use std::process::ExitCode;

const INDENT_WIDTH: usize = 2;
const MAX_INLINE_WIDTH: usize = 88;

#[derive(Clone, Debug, PartialEq, Eq)]
enum Token {
    Comment(String),
    StringLiteral(String),
    Iri(String),
    LParen,
    RParen,
    Equals,
    CaretCaret,
    Atom(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Node {
    PrefixDirective { prefix: String, iri: String },
    Application { name: String, args: Vec<Node> },
    TypedLiteral { value: Box<Node>, datatype: Box<Node> },
    LanguageLiteral { value: Box<Node>, language: String },
    Atom(String),
    Comment(String),
}

#[derive(Debug, PartialEq, Eq)]
struct ParseError(String);

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

fn main() -> ExitCode {
    let check_only = env::args().skip(1).any(|arg| arg == "--check");

    let mut input = String::new();
    if let Err(err) = io::stdin().read_to_string(&mut input) {
        eprintln!("owl-functional-format: failed to read stdin: {err}");
        return ExitCode::from(1);
    }

    let formatted = match format_document(&input) {
        Ok(output) => output,
        Err(err) => {
            eprintln!("owl-functional-format: {err}");
            return ExitCode::from(1);
        }
    };

    if check_only {
        if formatted == input {
            ExitCode::SUCCESS
        } else {
            eprintln!("owl-functional-format: input is not formatted");
            ExitCode::from(1)
        }
    } else {
        print!("{formatted}");
        ExitCode::SUCCESS
    }
}

fn format_document(input: &str) -> Result<String, ParseError> {
    let tokens = tokenize(input)?;
    let mut parser = Parser::new(tokens);
    let nodes = parser.parse_document()?;

    let mut output = String::new();
    let mut previous: Option<&Node> = None;

    for node in &nodes {
        if let Some(prev) = previous {
            if matches!((prev, node), (Node::PrefixDirective { .. }, Node::PrefixDirective { .. }))
                || matches!((prev, node), (Node::Comment(_), Node::Comment(_)))
            {
                output.push('\n');
            } else {
                output.push_str("\n\n");
            }
        }

        output.push_str(&render_node(node, 0));
        previous = Some(node);
    }

    output.push('\n');
    Ok(output)
}

fn tokenize(input: &str) -> Result<Vec<Token>, ParseError> {
    let bytes = input.as_bytes();
    let mut pos = 0;
    let mut tokens = Vec::new();

    while pos < bytes.len() {
        match bytes[pos] as char {
            ch if ch.is_whitespace() => pos += 1,
            '#' => {
                let start = pos;
                while pos < bytes.len() && bytes[pos] as char != '\n' {
                    pos += 1;
                }
                tokens.push(Token::Comment(input[start..pos].to_string()));
            }
            '"' => {
                let start = pos;
                pos += 1;
                while pos < bytes.len() {
                    match bytes[pos] as char {
                        '\\' => {
                            pos += 2;
                        }
                        '"' => {
                            pos += 1;
                            tokens.push(Token::StringLiteral(input[start..pos].to_string()));
                            break;
                        }
                        '\n' | '\r' => {
                            return Err(ParseError("unterminated string literal".into()));
                        }
                        _ => pos += 1,
                    }
                }

                if !matches!(tokens.last(), Some(Token::StringLiteral(_))) {
                    return Err(ParseError("unterminated string literal".into()));
                }
            }
            '(' => {
                tokens.push(Token::LParen);
                pos += 1;
            }
            ')' => {
                tokens.push(Token::RParen);
                pos += 1;
            }
            '=' => {
                tokens.push(Token::Equals);
                pos += 1;
            }
            '^' => {
                if input[pos..].starts_with("^^") {
                    tokens.push(Token::CaretCaret);
                    pos += 2;
                } else {
                    return Err(ParseError("unexpected `^`".into()));
                }
            }
            '<' => {
                if let Some(end) = scan_iri_end(input, pos) {
                    tokens.push(Token::Iri(input[pos..end].to_string()));
                    pos = end;
                } else if input[pos..].starts_with("<=") {
                    tokens.push(Token::Atom("<=".into()));
                    pos += 2;
                } else {
                    tokens.push(Token::Atom("<".into()));
                    pos += 1;
                }
            }
            '>' => {
                if input[pos..].starts_with(">=") {
                    tokens.push(Token::Atom(">=".into()));
                    pos += 2;
                } else {
                    tokens.push(Token::Atom(">".into()));
                    pos += 1;
                }
            }
            _ => {
                let start = pos;
                while pos < bytes.len() {
                    match bytes[pos] as char {
                        ch if ch.is_whitespace() => break,
                        '(' | ')' | '"' | '#' | '=' | '<' | '>' | '^' => break,
                        _ => pos += 1,
                    }
                }

                if start == pos {
                    return Err(ParseError(format!(
                        "unexpected character `{}`",
                        bytes[pos] as char
                    )));
                }

                tokens.push(Token::Atom(input[start..pos].to_string()));
            }
        }
    }

    Ok(tokens)
}

fn scan_iri_end(input: &str, start: usize) -> Option<usize> {
    let mut pos = start + 1;
    let bytes = input.as_bytes();

    while pos < bytes.len() {
        match bytes[pos] as char {
            '>' => return Some(pos + 1),
            ch if ch.is_whitespace() => return None,
            _ => pos += 1,
        }
    }

    None
}

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, pos: 0 }
    }

    fn parse_document(&mut self) -> Result<Vec<Node>, ParseError> {
        let mut nodes = Vec::new();
        while self.peek().is_some() {
            nodes.push(self.parse_node()?);
        }
        Ok(nodes)
    }

    fn parse_node(&mut self) -> Result<Node, ParseError> {
        match self.peek() {
            Some(Token::Comment(_)) => match self.next().unwrap() {
                Token::Comment(comment) => Ok(Node::Comment(comment)),
                _ => unreachable!(),
            },
            Some(Token::StringLiteral(_)) => {
                let value = self.parse_atomic_node()?;
                if self.consume_caret_caret() {
                    let datatype = self.parse_atomic_node()?;
                    Ok(Node::TypedLiteral {
                        value: Box::new(value),
                        datatype: Box::new(datatype),
                    })
                } else if let Some(Token::Atom(language)) = self.peek() {
                    if language.starts_with('@') {
                        let language = match self.next().unwrap() {
                            Token::Atom(language) => language,
                            _ => unreachable!(),
                        };
                        Ok(Node::LanguageLiteral {
                            value: Box::new(value),
                            language,
                        })
                    } else {
                        Ok(value)
                    }
                } else {
                    Ok(value)
                }
            }
            Some(Token::Atom(name)) => {
                if name == "Prefix" && self.peek_n(1) == Some(&Token::LParen) {
                    self.parse_prefix_directive()
                } else if self.peek_n(1) == Some(&Token::LParen) {
                    self.parse_application()
                } else {
                    let value = self.parse_atomic_node()?;
                    if self.consume_caret_caret() {
                        let datatype = self.parse_atomic_node()?;
                        Ok(Node::TypedLiteral {
                            value: Box::new(value),
                            datatype: Box::new(datatype),
                        })
                    } else {
                        Ok(value)
                    }
                }
            }
            Some(Token::Iri(_)) => Ok(self.parse_atomic_node()?),
            Some(Token::LParen) => Err(ParseError("unexpected `(`".into())),
            Some(Token::RParen) => Err(ParseError("unexpected `)`".into())),
            Some(Token::Equals) => Err(ParseError("unexpected `=`".into())),
            Some(Token::CaretCaret) => Err(ParseError("unexpected `^^`".into())),
            None => Err(ParseError("unexpected end of input".into())),
        }
    }

    fn parse_prefix_directive(&mut self) -> Result<Node, ParseError> {
        self.expect_atom("Prefix")?;
        self.expect(Token::LParen)?;
        let prefix = self.expect_atom_any()?;
        self.expect(Token::Equals)?;
        let iri = match self.next() {
            Some(Token::Iri(iri)) => iri,
            other => {
                return Err(ParseError(format!(
                    "expected IRI in Prefix directive, found {:?}",
                    other
                )))
            }
        };
        self.expect(Token::RParen)?;
        Ok(Node::PrefixDirective { prefix, iri })
    }

    fn parse_application(&mut self) -> Result<Node, ParseError> {
        let name = self.expect_atom_any()?;
        self.expect(Token::LParen)?;
        let mut args = Vec::new();
        while !matches!(self.peek(), Some(Token::RParen)) {
            if self.peek().is_none() {
                return Err(ParseError(format!("unterminated application `{name}`")));
            }
            args.push(self.parse_node()?);
        }
        self.expect(Token::RParen)?;
        Ok(Node::Application { name, args })
    }

    fn parse_atomic_node(&mut self) -> Result<Node, ParseError> {
        match self.next() {
            Some(Token::Atom(atom)) => Ok(Node::Atom(atom)),
            Some(Token::StringLiteral(literal)) => Ok(Node::Atom(literal)),
            Some(Token::Iri(iri)) => Ok(Node::Atom(iri)),
            other => Err(ParseError(format!("expected atom-like token, found {:?}", other))),
        }
    }

    fn expect_atom(&mut self, expected: &str) -> Result<(), ParseError> {
        match self.next() {
            Some(Token::Atom(atom)) if atom == expected => Ok(()),
            other => Err(ParseError(format!(
                "expected `{expected}`, found {:?}",
                other
            ))),
        }
    }

    fn expect_atom_any(&mut self) -> Result<String, ParseError> {
        match self.next() {
            Some(Token::Atom(atom)) => Ok(atom),
            other => Err(ParseError(format!("expected atom, found {:?}", other))),
        }
    }

    fn expect(&mut self, expected: Token) -> Result<(), ParseError> {
        match self.next() {
            Some(token) if token == expected => Ok(()),
            other => Err(ParseError(format!(
                "expected {:?}, found {:?}",
                expected, other
            ))),
        }
    }

    fn consume_caret_caret(&mut self) -> bool {
        if matches!(self.peek(), Some(Token::CaretCaret)) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn next(&mut self) -> Option<Token> {
        let token = self.tokens.get(self.pos).cloned();
        if token.is_some() {
            self.pos += 1;
        }
        token
    }

    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn peek_n(&self, offset: usize) -> Option<&Token> {
        self.tokens.get(self.pos + offset)
    }
}

fn render_node(node: &Node, indent: usize) -> String {
    match node {
        Node::Comment(comment) => format!("{}{}", spaces(indent), comment.trim_end()),
        _ if can_inline(node, indent) => format!("{}{}", spaces(indent), inline_repr(node).unwrap()),
        Node::PrefixDirective { .. }
        | Node::Atom(_)
        | Node::TypedLiteral { .. }
        | Node::LanguageLiteral { .. } => {
            format!("{}{}", spaces(indent), inline_repr(node).unwrap())
        }
        Node::Application { name, args } => {
            let mut output = String::new();
            output.push_str(&spaces(indent));
            output.push_str(name);
            output.push_str("(\n");

            for arg in args {
                output.push_str(&render_node(arg, indent + INDENT_WIDTH));
                output.push('\n');
            }

            output.push_str(&spaces(indent));
            output.push(')');
            output
        }
    }
}

fn can_inline(node: &Node, indent: usize) -> bool {
    if matches!(
        node,
        Node::Application { name, .. } if name == "Ontology"
    ) {
        return false;
    }

    inline_repr(node)
        .map(|rendered| indent + rendered.len() <= MAX_INLINE_WIDTH)
        .unwrap_or(false)
}

fn inline_repr(node: &Node) -> Option<String> {
    match node {
        Node::PrefixDirective { prefix, iri } => Some(format!("Prefix({prefix}={iri})")),
        Node::Application { name, args } => {
            let args = args
                .iter()
                .map(inline_repr)
                .collect::<Option<Vec<_>>>()?;
            Some(format!("{name}({})", args.join(" ")))
        }
        Node::TypedLiteral { value, datatype } => Some(format!(
            "{}^^{}",
            inline_repr(value)?,
            inline_repr(datatype)?
        )),
        Node::LanguageLiteral { value, language } => {
            Some(format!("{}{}", inline_repr(value)?, language))
        }
        Node::Atom(atom) => Some(atom.clone()),
        Node::Comment(_) => None,
    }
}

fn spaces(indent: usize) -> String {
    " ".repeat(indent)
}

#[cfg(test)]
mod tests {
    use super::format_document;

    #[test]
    fn formats_nested_ontology() {
        let input = r#"Prefix(owl:=<http://www.w3.org/2002/07/owl#>)
Ontology(<http://example.com>SubClassOf(:A ObjectSomeValuesFrom(:p :B)))"#;

        let expected = r#"Prefix(owl:=<http://www.w3.org/2002/07/owl#>)

Ontology(
  <http://example.com>
  SubClassOf(:A ObjectSomeValuesFrom(:p :B))
)
"#;

        assert_eq!(format_document(input).unwrap(), expected);
    }

    #[test]
    fn preserves_comments_as_own_lines() {
        let input = r#"# heading
Ontology(
# inside
SubClassOf(:A :B)
)"#;

        let expected = r#"# heading

Ontology(
  # inside
  SubClassOf(:A :B)
)
"#;

        assert_eq!(format_document(input).unwrap(), expected);
    }

    #[test]
    fn sample_is_idempotent() {
        let sample = include_str!("../../sample.owl");
        let once = format_document(sample).unwrap();
        let twice = format_document(&once).unwrap();
        assert_eq!(once, twice);
    }
}
