//! Micro Parser Combinators
//!
//! A lightweight and powerful Parser Combinator library for Rust.
//!
//! This is a port of the C library mpc (<https://github.com/orangeduck/mpc>)

use std::cell::RefCell;
use std::rc::Rc;

pub type MpcVal = Box<dyn std::any::Any>;

/// State Type
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct MpcState {
    pub pos: i64,
    pub row: i64,
    pub col: i64,
    pub term: i32,
}


/// Error Type
#[derive(Debug, Clone)]
pub struct MpcErr {
    pub state: MpcState,
    pub expected_num: i32,
    pub filename: String,
    pub failure: String,
    pub expected: Vec<String>,
    pub received: char,
    pub fatal: bool,
}

impl MpcErr {
    pub fn new(state: MpcState, expected: Vec<String>, failure: String, received: char) -> Self {
        MpcErr {
            state,
            expected_num: expected.len() as i32,
            filename: String::new(),
            failure,
            expected,
            received,
            fatal: false,
        }
    }

    pub fn print(&self) {
        println!("{}", self);
    }
}

impl std::fmt::Display for MpcErr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let filename = if self.filename.is_empty() {
            "<input>"
        } else {
            &self.filename
        };
        write!(
            f,
            "{}:{}:{}: error: {}",
            filename,
            self.state.row + 1,
            self.state.col + 1,
            self.failure
        )?;
        if !self.expected.is_empty() {
            let received = if self.received == '\0' {
                "end of input".to_string()
            } else {
                format!("'{}'", self.received)
            };
            write!(
                f,
                " (expected {}, received {})",
                self.expected.join(", "),
                received
            )?;
        }
        Ok(())
    }
}

/// Result Type
#[derive(Debug)]
pub enum MpcResult {
    Ok(MpcVal),
    Err(MpcErr),
}

/// Parser Type
#[derive(Clone)]
pub enum MpcParserType {
    Any,  // Matches any character
    Char(char),  // Matches specific character
    Range(char, char),  // Matches character in range
    OneOf(String),  // Matches any char in string
    NoneOf(String),  // Matches any char not in string
    Satisfy(fn(char) -> bool),  // Matches char satisfying function
    String(String),  // Matches exact string
    IString(String),  // Matches ASCII case-insensitive string
    Pass,  // Always succeeds, consumes no input
    Fail(String),  // Always fails with message
    Lift(fn() -> MpcVal),  // Consumes no input, returns result of function
    LiftVal(fn() -> MpcVal),  // Consumes no input, returns value
    Anchor(fn(char, char) -> bool),  // Consumes no input, checks condition
    State,  // Consumes no input, returns parser state
    // Combinators
    And(Vec<Box<MpcParser>>, fn(i32, Vec<MpcVal>) -> MpcVal),  // Sequence of parsers
    Or(Vec<Box<MpcParser>>),  // Alternative parsers
    Many(Box<MpcParser>, fn(i32, Vec<MpcVal>) -> MpcVal),  // Zero or more
    Many1(Box<MpcParser>, fn(i32, Vec<MpcVal>) -> MpcVal),  // One or more
    Count(i32, Box<MpcParser>, fn(i32, Vec<MpcVal>) -> MpcVal),  // Exactly n times
    SepBy(Box<MpcParser>, Box<MpcParser>, fn(i32, Vec<MpcVal>) -> MpcVal),  // Separated by
    SepBy1(Box<MpcParser>, Box<MpcParser>, fn(i32, Vec<MpcVal>) -> MpcVal),  // One or more separated by
    Not(Box<MpcParser>),  // Zero-width negative lookahead
    Cut(Box<MpcParser>, Option<String>),  // Non-backtracking commit / fatal error
    Apply(Box<MpcParser>, Rc<dyn Fn(MpcVal) -> MpcVal>),  // Closure transform
    AndFn(Vec<Box<MpcParser>>, Rc<dyn Fn(i32, Vec<MpcVal>) -> MpcVal>),  // Sequence with closure fold
    Ref(Rc<RefCell<Option<MpcParser>>>),  // Lazy forward/recursive parser reference
    // AST Building
    Tag(Box<MpcParser>, String),  // Add tag to result
    Root(Box<MpcParser>),  // Make root of AST
}

/// Parser
#[derive(Clone)]
pub struct MpcParser {
    pub name: String,
    pub parser_type: MpcParserType,
}

impl MpcParser {
    pub fn new(name: &str) -> Self {
        MpcParser {
            name: name.to_string(),
            parser_type: MpcParserType::Any, // placeholder
        }
    }
}

/// AST Type
#[derive(Debug, Clone, PartialEq)]
pub struct MpcAst {
    pub tag: String,
    pub contents: String,
    pub state: MpcState,
    pub end_state: MpcState,
    pub children_num: i32,
    pub children: Vec<Box<MpcAst>>,
}

impl MpcAst {
    pub fn new(tag: &str, contents: &str) -> Self {
        MpcAst {
            tag: tag.to_string(),
            contents: contents.to_string(),
            state: MpcState::default(),
            end_state: MpcState::default(),
            children_num: 0,
            children: Vec::new(),
        }
    }

    /// Returns the `(start, end)` `MpcState` span covered by this AST node.
    pub fn span(&self) -> (MpcState, MpcState) {
        (self.state, self.end_state)
    }

    pub fn add_child(&mut self, child: MpcAst) {
        self.children.push(Box::new(child));
        self.children_num = self.children.len() as i32;
    }

    pub fn add_tag(&mut self, tag: &str) {
        if self.tag.is_empty() {
            self.tag = tag.to_string();
        } else {
            self.tag = format!("{}|{}", self.tag, tag);
        }
    }

    pub fn print(&self) {
        self.print_recursive(0);
    }

    fn print_recursive(&self, depth: usize) {
        let indent = "  ".repeat(depth);
        println!("{}{}", indent, self.tag);
        if !self.contents.is_empty() {
            println!("{}  \"{}\"", indent, self.contents);
        }
        for child in &self.children {
            child.print_recursive(depth + 1);
        }
    }
}

// Basic Parsers

pub fn mpc_any() -> MpcParser {
    MpcParser {
        name: "any".to_string(),
        parser_type: MpcParserType::Any,
    }
}

pub fn mpc_char(c: char) -> MpcParser {
    MpcParser {
        name: format!("char:{}", c),
        parser_type: MpcParserType::Char(c),
    }
}

pub fn mpc_range(s: char, e: char) -> MpcParser {
    MpcParser {
        name: format!("range:{}-{}", s, e),
        parser_type: MpcParserType::Range(s, e),
    }
}

pub fn mpc_oneof(s: &str) -> MpcParser {
    MpcParser {
        name: format!("oneof:{}", s),
        parser_type: MpcParserType::OneOf(s.to_string()),
    }
}

pub fn mpc_noneof(s: &str) -> MpcParser {
    MpcParser {
        name: format!("noneof:{}", s),
        parser_type: MpcParserType::NoneOf(s.to_string()),
    }
}

pub fn mpc_satisfy(f: fn(char) -> bool) -> MpcParser {
    MpcParser {
        name: "satisfy".to_string(),
        parser_type: MpcParserType::Satisfy(f),
    }
}

pub fn mpc_string(s: &str) -> MpcParser {
    MpcParser {
        name: format!("string:{}", s),
        parser_type: MpcParserType::String(s.to_string()),
    }
}

/// Match `s` ASCII-case-insensitively, returning the original matched slice.
pub fn mpc_istring(s: &str) -> MpcParser {
    MpcParser {
        name: format!("istring:{}", s),
        parser_type: MpcParserType::IString(s.to_string()),
    }
}

// Other Parsers

pub fn mpc_pass() -> MpcParser {
    MpcParser {
        name: "pass".to_string(),
        parser_type: MpcParserType::Pass,
    }
}

pub fn mpc_fail(m: &str) -> MpcParser {
    MpcParser {
        name: format!("fail:{}", m),
        parser_type: MpcParserType::Fail(m.to_string()),
    }
}

pub fn mpc_lift(f: fn() -> MpcVal) -> MpcParser {
    MpcParser {
        name: "lift".to_string(),
        parser_type: MpcParserType::Lift(f),
    }
}

pub fn mpc_lift_val(f: fn() -> MpcVal) -> MpcParser {
    MpcParser {
        name: "lift_val".to_string(),
        parser_type: MpcParserType::LiftVal(f),
    }
}

pub fn mpc_anchor(f: fn(char, char) -> bool) -> MpcParser {
    MpcParser {
        name: "anchor".to_string(),
        parser_type: MpcParserType::Anchor(f),
    }
}

pub fn mpc_state() -> MpcParser {
    MpcParser {
        name: "state".to_string(),
        parser_type: MpcParserType::State,
    }
}

// Input Stream
pub struct MpcInput<'a> {
    pub filename: String,
    pub state: MpcState,
    pub string: &'a str,
    pub pos: usize,
}

impl<'a> MpcInput<'a> {
    pub fn new(filename: &str, string: &'a str) -> Self {
        MpcInput {
            filename: filename.to_string(),
            state: MpcState::default(),
            string,
            pos: 0,
        }
    }

    pub fn remaining(&self) -> &str {
        &self.string[self.pos..]
    }

    pub fn peek(&self) -> Option<char> {
        self.remaining().chars().next()
    }

    pub fn advance(&mut self) -> Option<char> {
        if let Some(c) = self.peek() {
            self.pos += c.len_utf8();
            self.state.pos += 1;
            if c == '\n' {
                self.state.col = 0;
                self.state.row += 1;
            } else {
                self.state.col += 1;
            }
            Some(c)
        } else {
            None
        }
    }
}

impl MpcParser {
    pub fn parse<'a>(&self, input: &mut MpcInput<'a>) -> MpcResult {
        match &self.parser_type {
            MpcParserType::Any => {
                if let Some(c) = input.advance() {
                    MpcResult::Ok(Box::new(c.to_string()))
                } else {
                    MpcResult::Err(MpcErr::new(input.state, vec!["any".to_string()], "unexpected end of input".to_string(), '\0'))
                }
            }
            MpcParserType::Char(expected) => {
                if let Some(c) = input.peek() {
                    if c == *expected {
                        input.advance();
                        MpcResult::Ok(Box::new(c.to_string()))
                    } else {
                        MpcResult::Err(MpcErr::new(input.state, vec![expected.to_string()], format!("expected '{}'", expected), c))
                    }
                } else {
                    MpcResult::Err(MpcErr::new(input.state, vec![expected.to_string()], format!("expected '{}'", expected), '\0'))
                }
            }
            MpcParserType::Range(start, end) => {
                if let Some(c) = input.peek() {
                    if c >= *start && c <= *end {
                        input.advance();
                        MpcResult::Ok(Box::new(c.to_string()))
                    } else {
                        MpcResult::Err(MpcErr::new(input.state, vec![format!("{}-{}", start, end)], format!("expected char in range {}-{}", start, end), c))
                    }
                } else {
                    MpcResult::Err(MpcErr::new(input.state, vec![format!("{}-{}", start, end)], format!("expected char in range {}-{}", start, end), '\0'))
                }
            }
            MpcParserType::OneOf(chars) => {
                if let Some(c) = input.peek() {
                    if chars.contains(c) {
                        input.advance();
                        MpcResult::Ok(Box::new(c.to_string()))
                    } else {
                        MpcResult::Err(MpcErr::new(input.state, vec![chars.clone()], format!("expected one of '{}'", chars), c))
                    }
                } else {
                    MpcResult::Err(MpcErr::new(input.state, vec![chars.clone()], format!("expected one of '{}'", chars), '\0'))
                }
            }
            MpcParserType::NoneOf(chars) => {
                if let Some(c) = input.peek() {
                    if !chars.contains(c) {
                        input.advance();
                        MpcResult::Ok(Box::new(c.to_string()))
                    } else {
                        MpcResult::Err(MpcErr::new(input.state, vec![format!("not {}", chars)], format!("unexpected one of '{}'", chars), c))
                    }
                } else {
                    MpcResult::Err(MpcErr::new(input.state, vec![format!("not {}", chars)], "unexpected end of input".to_string(), '\0'))
                }
            }
            MpcParserType::Satisfy(f) => {
                if let Some(c) = input.peek() {
                    if f(c) {
                        input.advance();
                        MpcResult::Ok(Box::new(c.to_string()))
                    } else {
                        MpcResult::Err(MpcErr::new(input.state, vec!["satisfy".to_string()], "char does not satisfy condition".to_string(), c))
                    }
                } else {
                    MpcResult::Err(MpcErr::new(input.state, vec!["satisfy".to_string()], "end of input".to_string(), '\0'))
                }
            }
            MpcParserType::String(s) => {
                let saved_pos = input.pos;
                let saved_state = input.state;
                for expected in s.chars() {
                    if let Some(c) = input.peek() {
                        if c == expected {
                            input.advance();
                        } else {
                            input.pos = saved_pos;
                            input.state = saved_state;
                            return MpcResult::Err(MpcErr::new(saved_state, vec![s.clone()], format!("expected '{}'", s), c));
                        }
                    } else {
                        input.pos = saved_pos;
                        input.state = saved_state;
                        return MpcResult::Err(MpcErr::new(saved_state, vec![s.clone()], format!("expected '{}'", s), '\0'));
                    }
                }
                MpcResult::Ok(Box::new(s.clone()))
            }
            MpcParserType::IString(s) => {
                let saved_pos = input.pos;
                let saved_state = input.state;
                let mut matched = String::new();
                for expected in s.chars() {
                    if let Some(c) = input.peek() {
                        if c.eq_ignore_ascii_case(&expected) {
                            matched.push(c);
                            input.advance();
                        } else {
                            input.pos = saved_pos;
                            input.state = saved_state;
                            return MpcResult::Err(MpcErr::new(saved_state, vec![s.clone()], format!("expected '{}'", s), c));
                        }
                    } else {
                        input.pos = saved_pos;
                        input.state = saved_state;
                        return MpcResult::Err(MpcErr::new(saved_state, vec![s.clone()], format!("expected '{}'", s), '\0'));
                    }
                }
                MpcResult::Ok(Box::new(matched))
            }
            MpcParserType::Pass => {
                MpcResult::Ok(Box::new(()))
            }
            MpcParserType::Fail(msg) => {
                MpcResult::Err(MpcErr::new(input.state, vec![], msg.clone(), '\0'))
            }
            MpcParserType::Lift(f) => {
                MpcResult::Ok(f())
            }
            MpcParserType::LiftVal(f) => {
                MpcResult::Ok(f())
            }
            MpcParserType::Anchor(f) => {
                let prev = if input.pos == 0 {
                    '\0'
                } else {
                    input.string[..input.pos].chars().next_back().unwrap_or('\0')
                };
                let next = input.peek().unwrap_or('\0');
                if f(prev, next) {
                    MpcResult::Ok(Box::new(()))
                } else {
                    MpcResult::Err(MpcErr::new(
                        input.state,
                        vec![self.name.clone()],
                        format!("expected {}", self.name),
                        next,
                    ))
                }
            }
            MpcParserType::State => {
                MpcResult::Ok(Box::new(input.state))
            }
            MpcParserType::And(ref parsers, fold) => {
                let saved_pos = input.pos;
                let saved_state = input.state;
                let mut results = Vec::new();
                for parser in parsers {
                    match parser.parse(input) {
                        MpcResult::Ok(val) => results.push(val),
                        MpcResult::Err(e) => {
                            input.pos = saved_pos;
                            input.state = saved_state;
                            return MpcResult::Err(e);
                        }
                    }
                }
                let folded = fold(results.len() as i32, results);
                MpcResult::Ok(folded)
            }
            MpcParserType::Tag(ref parser, ref tag) => {
                let start_state = input.state;
                match parser.parse(input) {
                    MpcResult::Ok(val) => {
                        let end_state = input.state;
                        let val = match val.downcast::<MpcAst>() {
                            Ok(mut ast) => {
                                ast.add_tag(tag);
                                ast.end_state = end_state;
                                return MpcResult::Ok(ast);
                            }
                            Err(val) => val,
                        };
                        let mut ast = match val.downcast::<String>() {
                            Ok(s) => MpcAst::new(tag, &s),
                            Err(_) => MpcAst::new(tag, ""),
                        };
                        ast.state = start_state;
                        ast.end_state = end_state;
                        MpcResult::Ok(Box::new(ast))
                    }
                    MpcResult::Err(e) => MpcResult::Err(e),
                }
            }
            MpcParserType::Root(ref parser) => {
                let start_state = input.state;
                match parser.parse(input) {
                    MpcResult::Ok(val) => {
                        let end_state = input.state;
                        let val = match val.downcast::<MpcAst>() {
                            Ok(mut ast) => {
                                if ast.tag.is_empty() {
                                    ast.tag = ">".to_string();
                                } else if ast.tag != ">" && !ast.tag.starts_with(">|") {
                                    ast.tag = format!(">|{}", ast.tag);
                                }
                                ast.end_state = end_state;
                                return MpcResult::Ok(ast);
                            }
                            Err(val) => val,
                        };
                        let mut ast = match val.downcast::<String>() {
                            Ok(s) => MpcAst::new(">", &s),
                            Err(_) => MpcAst::new(">", ""),
                        };
                        ast.state = start_state;
                        ast.end_state = end_state;
                        MpcResult::Ok(Box::new(ast))
                    }
                    MpcResult::Err(e) => MpcResult::Err(e),
                }
            }
            MpcParserType::Or(ref parsers) => {
                let mut last_err = None;
                for parser in parsers {
                    let saved_pos = input.pos;
                    let saved_state = input.state;
                    match parser.parse(input) {
                        MpcResult::Ok(val) => return MpcResult::Ok(val),
                        MpcResult::Err(e) => {
                            if e.fatal {
                                return MpcResult::Err(e);
                            }
                            input.pos = saved_pos;
                            input.state = saved_state;
                            last_err = Some(e);
                        }
                    }
                }
                MpcResult::Err(last_err.unwrap_or_else(|| MpcErr::new(input.state, vec!["or".to_string()], "no alternatives matched".to_string(), '\0')))
            }
            MpcParserType::Many(ref parser, fold) => {
                let mut results = Vec::new();
                loop {
                    let before = input.pos;
                    match parser.parse(input) {
                        MpcResult::Ok(val) => {
                            results.push(val);
                            if input.pos == before {
                                break;
                            }
                        }
                        MpcResult::Err(e) => {
                            if e.fatal {
                                return MpcResult::Err(e);
                            }
                            break;
                        }
                    }
                }
                let folded = fold(results.len() as i32, results);
                MpcResult::Ok(folded)
            }
            MpcParserType::Many1(ref parser, fold) => {
                let mut results = Vec::new();
                let first = match parser.parse(input) {
                    MpcResult::Ok(val) => val,
                    MpcResult::Err(e) => return MpcResult::Err(e),
                };
                results.push(first);
                loop {
                    let before = input.pos;
                    match parser.parse(input) {
                        MpcResult::Ok(val) => {
                            results.push(val);
                            if input.pos == before {
                                break;
                            }
                        }
                        MpcResult::Err(e) => {
                            if e.fatal {
                                return MpcResult::Err(e);
                            }
                            break;
                        }
                    }
                }
                let folded = fold(results.len() as i32, results);
                MpcResult::Ok(folded)
            }
            MpcParserType::Count(n, ref parser, fold) => {
                let saved_pos = input.pos;
                let saved_state = input.state;
                let mut results = Vec::new();
                for _ in 0..*n {
                    match parser.parse(input) {
                        MpcResult::Ok(val) => results.push(val),
                        MpcResult::Err(e) => {
                            input.pos = saved_pos;
                            input.state = saved_state;
                            return MpcResult::Err(e);
                        }
                    }
                }
                let folded = fold(results.len() as i32, results);
                MpcResult::Ok(folded)
            }
            MpcParserType::SepBy(ref parser, ref sep, fold) => {
                let mut results = Vec::new();
                // Optional first parser
                if let MpcResult::Ok(val) = parser.parse(input) {
                    results.push(val);
                    loop {
                        let saved_pos = input.pos;
                        let saved_state = input.state;
                        match sep.parse(input) {
                            MpcResult::Ok(_) => {
                                match parser.parse(input) {
                                    MpcResult::Ok(val) => results.push(val),
                                    MpcResult::Err(_) => {
                                        input.pos = saved_pos;
                                        input.state = saved_state;
                                        break;
                                    }
                                }
                            }
                            MpcResult::Err(_) => break,
                        }
                    }
                }
                let folded = fold(results.len() as i32, results);
                MpcResult::Ok(folded)
            }
            MpcParserType::SepBy1(ref parser, ref sep, fold) => {
                let mut results = Vec::new();
                // First parser required
                let first = match parser.parse(input) {
                    MpcResult::Ok(val) => val,
                    MpcResult::Err(e) => return MpcResult::Err(e),
                };
                results.push(first);
                loop {
                    let saved_pos = input.pos;
                    let saved_state = input.state;
                    match sep.parse(input) {
                        MpcResult::Ok(_) => {
                            match parser.parse(input) {
                                MpcResult::Ok(val) => results.push(val),
                                MpcResult::Err(_) => {
                                    input.pos = saved_pos;
                                    input.state = saved_state;
                                    break;
                                }
                            }
                        }
                        MpcResult::Err(_) => break,
                    }
                }
                let folded = fold(results.len() as i32, results);
                MpcResult::Ok(folded)
            }
            MpcParserType::Not(ref parser) => {
                let saved_pos = input.pos;
                let saved_state = input.state;
                let res = parser.parse(input);
                input.pos = saved_pos;
                input.state = saved_state;
                match res {
                    MpcResult::Ok(_) => MpcResult::Err(MpcErr::new(
                        saved_state,
                        vec![format!("not({})", parser.name)],
                        format!("unexpected {}", parser.name),
                        input.peek().unwrap_or('\0'),
                    )),
                    MpcResult::Err(_) => MpcResult::Ok(Box::new(())),
                }
            }
            MpcParserType::Cut(ref parser, ref msg) => match parser.parse(input) {
                MpcResult::Ok(val) => MpcResult::Ok(val),
                MpcResult::Err(mut e) => {
                    e.fatal = true;
                    if let Some(m) = msg {
                        e.failure = m.clone();
                    }
                    MpcResult::Err(e)
                }
            },
            MpcParserType::Apply(ref parser, ref f) => match parser.parse(input) {
                MpcResult::Ok(val) => MpcResult::Ok(f(val)),
                MpcResult::Err(e) => MpcResult::Err(e),
            },
            MpcParserType::AndFn(ref parsers, ref fold) => {
                let saved_pos = input.pos;
                let saved_state = input.state;
                let mut results = Vec::new();
                for parser in parsers {
                    match parser.parse(input) {
                        MpcResult::Ok(val) => results.push(val),
                        MpcResult::Err(e) => {
                            input.pos = saved_pos;
                            input.state = saved_state;
                            return MpcResult::Err(e);
                        }
                    }
                }
                MpcResult::Ok(fold(results.len() as i32, results))
            }
            MpcParserType::Ref(ref slot) => {
                let inner = slot.borrow().as_ref().cloned();
                match inner {
                    Some(p) => p.parse(input),
                    None => MpcResult::Err(MpcErr::new(
                        input.state,
                        vec![self.name.clone()],
                        format!("undefined recursive parser '{}'", self.name),
                        input.peek().unwrap_or('\0'),
                    )),
                }
            }
        }
    }
}

/// Streaming match result from `mpc_parse_input`.
#[derive(Debug)]
pub struct MpcInputMatch {
    pub val: MpcVal,
    pub start: MpcState,
    pub end: MpcState,
}

/// Parse from an existing `MpcInput` cursor, preserving `row`/`col`/`pos` across multiple calls.
pub fn mpc_parse_input<'a>(
    input: &mut MpcInput<'a>,
    parser: &MpcParser,
) -> Result<MpcInputMatch, MpcErr> {
    let start = input.state;
    match parser.parse(input) {
        MpcResult::Ok(val) => Ok(MpcInputMatch {
            val,
            start,
            end: input.state,
        }),
        MpcResult::Err(mut e) => {
            if e.filename.is_empty() {
                e.filename = input.filename.clone();
            }
            Err(e)
        }
    }
}

/// Prefix match result exposing consumed `start..end` `MpcState` and remaining slice.
#[derive(Debug)]
pub struct MpcPrefixMatch<'a> {
    pub val: MpcVal,
    pub start: MpcState,
    pub end: MpcState,
    pub rest: &'a str,
}

/// Parse a prefix of `string`, returning the matched value, `start..end` states, and remaining slice.
pub fn mpc_parse_prefix<'a>(
    filename: &str,
    string: &'a str,
    parser: &MpcParser,
) -> Result<MpcPrefixMatch<'a>, MpcErr> {
    let mut input = MpcInput::new(filename, string);
    let start = input.state;
    match parser.parse(&mut input) {
        MpcResult::Ok(val) => Ok(MpcPrefixMatch {
            val,
            start,
            end: input.state,
            rest: &string[input.pos..],
        }),
        MpcResult::Err(mut e) => {
            if e.filename.is_empty() {
                e.filename = filename.to_string();
            }
            Err(e)
        }
    }
}

// Main parsing function
pub fn mpc_parse(filename: &str, string: &str, parser: &MpcParser) -> MpcResult {
    let mut input = MpcInput::new(filename, string);
    match parser.parse(&mut input) {
        MpcResult::Ok(val) => MpcResult::Ok(val),
        MpcResult::Err(mut e) => {
            if e.filename.is_empty() {
                e.filename = filename.to_string();
            }
            MpcResult::Err(e)
        }
    }
}

// Combinator Parsers

pub fn mpc_and(parsers: Vec<MpcParser>, fold: fn(i32, Vec<MpcVal>) -> MpcVal) -> MpcParser {
    MpcParser {
        name: "and".to_string(),
        parser_type: MpcParserType::And(parsers.into_iter().map(Box::new).collect(), fold),
    }
}

pub fn mpc_or(parsers: Vec<MpcParser>) -> MpcParser {
    MpcParser {
        name: "or".to_string(),
        parser_type: MpcParserType::Or(parsers.into_iter().map(Box::new).collect()),
    }
}

pub fn mpc_maybe(parser: MpcParser) -> MpcParser {
    MpcParser {
        name: "maybe".to_string(),
        parser_type: MpcParserType::Or(vec![Box::new(parser), Box::new(mpc_pass())]),
    }
}

pub fn mpc_many(parser: MpcParser, fold: fn(i32, Vec<MpcVal>) -> MpcVal) -> MpcParser {
    MpcParser {
        name: "many".to_string(),
        parser_type: MpcParserType::Many(Box::new(parser), fold),
    }
}

pub fn mpc_many1(parser: MpcParser, fold: fn(i32, Vec<MpcVal>) -> MpcVal) -> MpcParser {
    MpcParser {
        name: "many1".to_string(),
        parser_type: MpcParserType::Many1(Box::new(parser), fold),
    }
}

pub fn mpc_count(n: i32, parser: MpcParser, fold: fn(i32, Vec<MpcVal>) -> MpcVal) -> MpcParser {
    MpcParser {
        name: format!("count:{}", n),
        parser_type: MpcParserType::Count(n, Box::new(parser), fold),
    }
}

pub fn mpc_sepby(parser: MpcParser, sep: MpcParser, fold: fn(i32, Vec<MpcVal>) -> MpcVal) -> MpcParser {
    MpcParser {
        name: "sepby".to_string(),
        parser_type: MpcParserType::SepBy(Box::new(parser), Box::new(sep), fold),
    }
}

pub fn mpc_sepby1(parser: MpcParser, sep: MpcParser, fold: fn(i32, Vec<MpcVal>) -> MpcVal) -> MpcParser {
    MpcParser {
        name: "sepby1".to_string(),
        parser_type: MpcParserType::SepBy1(Box::new(parser), Box::new(sep), fold),
    }
}

/// Zero-width negative lookahead: succeeds iff `parser` fails, never consuming input.
pub fn mpc_not(parser: MpcParser) -> MpcParser {
    MpcParser {
        name: format!("not:{}", parser.name),
        parser_type: MpcParserType::Not(Box::new(parser)),
    }
}

/// Mark failures from `parser` as fatal (non-backtracking across `mpc_or` and `mpc_many`).
pub fn mpc_cut(parser: MpcParser) -> MpcParser {
    MpcParser {
        name: format!("cut:{}", parser.name),
        parser_type: MpcParserType::Cut(Box::new(parser), None),
    }
}

/// Mark failures from `parser` as fatal with a custom error message `msg`.
pub fn mpc_expect(parser: MpcParser, msg: &str) -> MpcParser {
    MpcParser {
        name: format!("expect:{}", parser.name),
        parser_type: MpcParserType::Cut(Box::new(parser), Some(msg.to_string())),
    }
}

/// Fold helper returning the second element (`xs[1]`), useful for `mpc_between`.
pub fn mpcf_snd(_n: i32, xs: Vec<MpcVal>) -> MpcVal {
    if xs.len() < 2 {
        Box::new(())
    } else {
        xs.into_iter().nth(1).unwrap()
    }
}

/// Parse `inner` delimited by `open` and `close`, returning `inner`'s result.
pub fn mpc_between(open: MpcParser, close: MpcParser, inner: MpcParser) -> MpcParser {
    mpc_and(vec![open, inner, close], mpcf_snd)
}

/// Parse `parser` surrounded by optional whitespace (`mpc_whitespaces()`).
pub fn mpc_tok(parser: MpcParser) -> MpcParser {
    mpc_between(mpc_whitespaces(), mpc_whitespaces(), parser)
}

/// Parse exact string `s` surrounded by optional whitespace (`mpc_whitespaces()`).
pub fn mpc_sym(s: &str) -> MpcParser {
    mpc_tok(mpc_string(s))
}

/// Match exact keyword `s` followed by a non-identifier boundary.
pub fn mpc_keyword(s: &str) -> MpcParser {
    mpc_and(
        vec![mpc_string(s), mpc_not(mpc_or(vec![mpc_alphanum(), mpc_underscore()]))],
        mpcf_fst,
    )
}

/// Match ASCII-case-insensitive keyword `s` followed by a non-identifier boundary.
pub fn mpc_ikeyword(s: &str) -> MpcParser {
    mpc_and(
        vec![mpc_istring(s), mpc_not(mpc_or(vec![mpc_alphanum(), mpc_underscore()]))],
        mpcf_fst,
    )
}

/// Match a single-line comment starting with `prefix` up to (not including) `\n` or EOF.
pub fn mpc_line_comment(prefix: &str) -> MpcParser {
    mpc_and(
        vec![
            mpc_string(prefix),
            mpc_many(mpc_noneof("\n"), mpcf_strfold),
        ],
        mpcf_strfold,
    )
}

/// Match a block comment delimited by `open` and `close`.
pub fn mpc_block_comment(open: &str, close: &str) -> MpcParser {
    let body_char = mpc_and(vec![mpc_not(mpc_string(close)), mpc_any()], mpcf_snd);
    mpc_and(
        vec![
            mpc_string(open),
            mpc_many(body_char, mpcf_strfold),
            mpc_expect(mpc_string(close), &format!("unterminated block comment (expected '{}')", close)),
        ],
        mpcf_strfold,
    )
}

/// Match zero or more whitespace characters or any of the provided comment parsers.
pub fn mpc_trivia(comments: Vec<MpcParser>) -> MpcParser {
    let mut alts = vec![mpc_whitespace()];
    alts.extend(comments);
    mpc_many(mpc_or(alts), mpcf_strfold)
}

/// Parse `parser` surrounded by custom `trivia` (e.g., whitespace + comments).
pub fn mpc_tok_with(parser: MpcParser, trivia: MpcParser) -> MpcParser {
    mpc_between(trivia.clone(), trivia, parser)
}

/// Create a named forward-reference parser for recursive grammars, later bound with `mpc_define`.
pub fn mpc_new(name: &str) -> MpcParser {
    MpcParser {
        name: name.to_string(),
        parser_type: MpcParserType::Ref(Rc::new(RefCell::new(None))),
    }
}

/// Bind a forward-reference parser created by `mpc_new` to its actual definition.
pub fn mpc_define(target: &MpcParser, inner: MpcParser) -> Result<(), String> {
    match &target.parser_type {
        MpcParserType::Ref(slot) => {
            *slot.borrow_mut() = Some(inner);
            Ok(())
        }
        _ => Err(format!("'{}' was not created with mpc_new", target.name)),
    }
}

/// Transform an `MpcParser` output with a closure (no static function pointer required).
pub fn mpc_apply<F>(parser: MpcParser, f: F) -> MpcParser
where
    F: Fn(MpcVal) -> MpcVal + 'static,
{
    MpcParser {
        name: format!("apply:{}", parser.name),
        parser_type: MpcParserType::Apply(Box::new(parser), Rc::new(f)),
    }
}

/// Sequence parsers with a closure fold (`Fn(i32, Vec<MpcVal>) -> MpcVal`).
pub fn mpc_and_fn<F>(parsers: Vec<MpcParser>, fold: F) -> MpcParser
where
    F: Fn(i32, Vec<MpcVal>) -> MpcVal + 'static,
{
    MpcParser {
        name: "and_fn".to_string(),
        parser_type: MpcParserType::AndFn(parsers.into_iter().map(Box::new).collect(), Rc::new(fold)),
    }
}

/// Strongly-typed parser combinator wrapper eliminating `Box<dyn Any>` downcasting.
#[derive(Clone)]
pub struct TypedParser<T: 'static> {
    func: Rc<dyn Fn(&mut MpcInput<'_>) -> Result<T, MpcErr>>,
}

impl<T: 'static> TypedParser<T> {
    pub fn new<F>(f: F) -> Self
    where
        F: Fn(&mut MpcInput<'_>) -> Result<T, MpcErr> + 'static,
    {
        Self { func: Rc::new(f) }
    }

    /// Wrap an `MpcParser` that yields `T` (e.g., `String` or `MpcAst`).
    pub fn from_mpc(parser: MpcParser) -> Self {
        Self::new(move |input| match parser.parse(input) {
            MpcResult::Ok(val) => val.downcast::<T>().map(|b| *b).map_err(|_| {
                MpcErr::new(
                    input.state,
                    vec![],
                    "typed parser downcast mismatch".to_string(),
                    '\0',
                )
            }),
            MpcResult::Err(e) => Err(e),
        })
    }

    pub fn parse(&self, filename: &str, input_str: &str) -> Result<T, MpcErr> {
        let mut input = MpcInput::new(filename, input_str);
        (self.func)(&mut input).map_err(|mut e| {
            if e.filename.is_empty() {
                e.filename = filename.to_string();
            }
            e
        })
    }

    pub fn map<U: 'static, F>(self, f: F) -> TypedParser<U>
    where
        F: Fn(T) -> U + 'static,
    {
        TypedParser::new(move |input| (self.func)(input).map(&f))
    }

    pub fn and<U: 'static>(self, other: TypedParser<U>) -> TypedParser<(T, U)> {
        TypedParser::new(move |input| {
            let saved_pos = input.pos;
            let saved_state = input.state;
            let a = (self.func)(input)?;
            match (other.func)(input) {
                Ok(b) => Ok((a, b)),
                Err(e) => {
                    input.pos = saved_pos;
                    input.state = saved_state;
                    Err(e)
                }
            }
        })
    }

    pub fn or(self, other: TypedParser<T>) -> TypedParser<T> {
        TypedParser::new(move |input| {
            let saved_pos = input.pos;
            let saved_state = input.state;
            match (self.func)(input) {
                Ok(v) => Ok(v),
                Err(_) => {
                    input.pos = saved_pos;
                    input.state = saved_state;
                    (other.func)(input)
                }
            }
        })
    }

    pub fn many(self) -> TypedParser<Vec<T>> {
        TypedParser::new(move |input| {
            let mut out = Vec::new();
            loop {
                let before = input.pos;
                match (self.func)(input) {
                    Ok(v) => {
                        out.push(v);
                        if input.pos == before {
                            break;
                        }
                    }
                    Err(_) => break,
                }
            }
            Ok(out)
        })
    }
}

/// Operator associativity for `PrattParser`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Assoc {
    Left,
    Right,
}

struct PrefixRule<T: 'static> {
    op: MpcParser,
    prec: u8,
    reduce: Rc<dyn Fn(T) -> T>,
}

struct PostfixRule<T: 'static> {
    op: MpcParser,
    prec: u8,
    reduce: Rc<dyn Fn(T) -> T>,
}

struct InfixRule<T: 'static> {
    op: MpcParser,
    prec: u8,
    assoc: Assoc,
    reduce: Rc<dyn Fn(T, T) -> T>,
}

/// Declarative precedence-climbing / Pratt expression parser builder on top of `TypedParser<T>`.
pub struct PrattParser<T: 'static> {
    atom: TypedParser<T>,
    prefixes: Vec<PrefixRule<T>>,
    postfixes: Vec<PostfixRule<T>>,
    infixes: Vec<InfixRule<T>>,
}

impl<T: 'static> PrattParser<T> {
    pub fn new(atom: TypedParser<T>) -> Self {
        Self {
            atom,
            prefixes: Vec::new(),
            postfixes: Vec::new(),
            infixes: Vec::new(),
        }
    }

    pub fn prefix<F>(mut self, op: MpcParser, prec: u8, reduce: F) -> Self
    where
        F: Fn(T) -> T + 'static,
    {
        self.prefixes.push(PrefixRule {
            op,
            prec,
            reduce: Rc::new(reduce),
        });
        self
    }

    pub fn postfix<F>(mut self, op: MpcParser, prec: u8, reduce: F) -> Self
    where
        F: Fn(T) -> T + 'static,
    {
        self.postfixes.push(PostfixRule {
            op,
            prec,
            reduce: Rc::new(reduce),
        });
        self
    }

    pub fn infix_left<F>(mut self, op: MpcParser, prec: u8, reduce: F) -> Self
    where
        F: Fn(T, T) -> T + 'static,
    {
        self.infixes.push(InfixRule {
            op,
            prec,
            assoc: Assoc::Left,
            reduce: Rc::new(reduce),
        });
        self
    }

    pub fn infix_right<F>(mut self, op: MpcParser, prec: u8, reduce: F) -> Self
    where
        F: Fn(T, T) -> T + 'static,
    {
        self.infixes.push(InfixRule {
            op,
            prec,
            assoc: Assoc::Right,
            reduce: Rc::new(reduce),
        });
        self
    }

    pub fn build(self) -> TypedParser<T> {
        let state = Rc::new(self);
        fn parse_bp<T: 'static>(
            pratt: &Rc<PrattParser<T>>,
            input: &mut MpcInput<'_>,
            min_bp: u8,
        ) -> Result<T, MpcErr> {
            let mut lhs: Option<T> = None;
            for pre in &pratt.prefixes {
                let saved_pos = input.pos;
                let saved_state = input.state;
                if let MpcResult::Ok(_) = pre.op.parse(input) {
                    let rhs = parse_bp(pratt, input, pre.prec)?;
                    lhs = Some((pre.reduce)(rhs));
                    break;
                }
                input.pos = saved_pos;
                input.state = saved_state;
            }
            let mut lhs = match lhs {
                Some(v) => v,
                None => (pratt.atom.func)(input)?,
            };

            loop {
                let mut matched_postfix = false;
                for post in &pratt.postfixes {
                    if post.prec < min_bp {
                        continue;
                    }
                    let saved_pos = input.pos;
                    let saved_state = input.state;
                    if let MpcResult::Ok(_) = post.op.parse(input) {
                        lhs = (post.reduce)(lhs);
                        matched_postfix = true;
                        break;
                    }
                    input.pos = saved_pos;
                    input.state = saved_state;
                }
                if matched_postfix {
                    continue;
                }

                let mut matched_infix = false;
                for inf in &pratt.infixes {
                    if inf.prec < min_bp {
                        continue;
                    }
                    let saved_pos = input.pos;
                    let saved_state = input.state;
                    if let MpcResult::Ok(_) = inf.op.parse(input) {
                        let next_bp = match inf.assoc {
                            Assoc::Left => inf.prec.saturating_add(1),
                            Assoc::Right => inf.prec,
                        };
                        let rhs = parse_bp(pratt, input, next_bp)?;
                        lhs = (inf.reduce)(lhs, rhs);
                        matched_infix = true;
                        break;
                    }
                    input.pos = saved_pos;
                    input.state = saved_state;
                }
                if !matched_infix {
                    break;
                }
            }
            Ok(lhs)
        }

        TypedParser::new(move |input| parse_bp(&state, input, 0))
    }
}

// Common Fold Functions

pub fn mpcf_strfold(_n: i32, xs: Vec<MpcVal>) -> MpcVal {
    let mut result = String::new();
    for x in xs {
        if let Ok(s) = x.downcast::<String>() {
            result.push_str(&s);
        }
    }
    Box::new(result)
}

pub fn mpcf_fst(_n: i32, xs: Vec<MpcVal>) -> MpcVal {
    if xs.is_empty() {
        Box::new(())
    } else {
        xs.into_iter().next().unwrap()
    }
}

pub fn mpcf_null(_n: i32, _xs: Vec<MpcVal>) -> MpcVal {
    Box::new(())
}

pub fn mpcf_fold_ast(_n: i32, xs: Vec<MpcVal>) -> MpcVal {
    let mut children: Vec<MpcAst> = Vec::new();
    for x in xs {
        let x = match x.downcast::<MpcAst>() {
            Ok(ast) => {
                if ast.tag.is_empty() && ast.contents.is_empty() && !ast.children.is_empty() {
                    children.extend(ast.children.into_iter().map(|c| *c));
                } else {
                    children.push(*ast);
                }
                continue;
            }
            Err(x) => x,
        };
        if let Ok(s) = x.downcast::<String>() {
            if !s.is_empty() {
                children.push(MpcAst::new("", &s));
            }
        }
    }
    if children.is_empty() {
        return Box::new(MpcAst::new("", ""));
    }
    if children.len() == 1 {
        return Box::new(children.into_iter().next().unwrap());
    }
    let mut parent = MpcAst::new("", "");
    parent.state = children[0].state;
    parent.end_state = children.last().unwrap().end_state;
    for child in children {
        parent.add_child(child);
    }
    Box::new(parent)
}

// Utility Parsers

pub fn mpc_eoi() -> MpcParser {
    MpcParser {
        name: "eoi".to_string(),
        parser_type: MpcParserType::Anchor(|_prev, next| next == '\0'),
    }
}

pub fn mpc_soi() -> MpcParser {
    MpcParser {
        name: "soi".to_string(),
        parser_type: MpcParserType::Anchor(|prev, _next| prev == '\0'),
    }
}

pub fn mpc_boundary() -> MpcParser {
    mpc_boundary_newline()
}

pub fn mpc_boundary_newline() -> MpcParser {
    MpcParser {
        name: "boundary_newline".to_string(),
        parser_type: MpcParserType::Anchor(|prev, next| {
            (prev == '\0' || (!prev.is_alphanumeric() && prev != '_')) &&
            (next == '\0' || (!next.is_alphanumeric() && next != '_'))
        }),
    }
}

pub fn mpc_whitespace() -> MpcParser {
    mpc_oneof(" \t\n\r")
}

pub fn mpc_whitespaces() -> MpcParser {
    mpc_many(mpc_whitespace(), mpcf_strfold)
}

pub fn mpc_blank() -> MpcParser {
    mpc_oneof(" \t")
}

pub fn mpc_newline() -> MpcParser {
    mpc_char('\n')
}

pub fn mpc_tab() -> MpcParser {
    mpc_char('\t')
}

pub fn mpc_escape() -> MpcParser {
    mpc_char('\\')
}

pub fn mpc_digit() -> MpcParser {
    mpc_range('0', '9')
}

pub fn mpc_hexdigit() -> MpcParser {
    mpc_or(vec![mpc_range('0', '9'), mpc_range('a', 'f'), mpc_range('A', 'F')])
}

pub fn mpc_octdigit() -> MpcParser {
    mpc_range('0', '7')
}

pub fn mpc_digits() -> MpcParser {
    mpc_many1(mpc_digit(), mpcf_strfold)
}

pub fn mpc_hexdigits() -> MpcParser {
    mpc_many1(mpc_hexdigit(), mpcf_strfold)
}

pub fn mpc_octdigits() -> MpcParser {
    mpc_many1(mpc_octdigit(), mpcf_strfold)
}

pub fn mpc_lower() -> MpcParser {
    mpc_range('a', 'z')
}

pub fn mpc_upper() -> MpcParser {
    mpc_range('A', 'Z')
}

pub fn mpc_alpha() -> MpcParser {
    mpc_or(vec![mpc_lower(), mpc_upper()])
}

pub fn mpc_underscore() -> MpcParser {
    mpc_char('_')
}

pub fn mpc_alphanum() -> MpcParser {
    mpc_or(vec![mpc_alpha(), mpc_digit()])
}

pub fn mpc_int() -> MpcParser {
    mpc_and(vec![mpc_maybe(mpc_oneof("+-")), mpc_digits()], mpcf_strfold)
}

/// Match an unsigned decimal integer (`[0-9]+`, without consuming leading `+-`).
pub fn mpc_uint() -> MpcParser {
    mpc_digits()
}

/// Match a binary integer literal (`0b`/`0B` followed by `[01]+`).
pub fn mpc_bin() -> MpcParser {
    mpc_and(
        vec![
            mpc_or(vec![mpc_string("0b"), mpc_string("0B")]),
            mpc_many1(mpc_oneof("01"), mpcf_strfold),
        ],
        mpcf_strfold,
    )
}

/// Match a custom-prefixed integer literal in `radix` (`2..=36`), e.g. `mpc_radix("#X", 16)` for BCPL.
pub fn mpc_radix(prefix: &str, radix: u32) -> MpcParser {
    let valid: String = "0123456789abcdefghijklmnopqrstuvwxyz"
        .chars()
        .take(radix.clamp(2, 36) as usize)
        .flat_map(|c| if c.is_ascii_alphabetic() { vec![c, c.to_ascii_uppercase()] } else { vec![c] })
        .collect();
    mpc_and(
        vec![mpc_string(prefix), mpc_many1(mpc_oneof(&valid), mpcf_strfold)],
        mpcf_strfold,
    )
}

pub fn mpc_hex() -> MpcParser {
    mpc_and(
        vec![mpc_or(vec![mpc_string("0x"), mpc_string("0X")]), mpc_hexdigits()],
        mpcf_strfold,
    )
}

pub fn mpc_oct() -> MpcParser {
    mpc_and(
        vec![
            mpc_or(vec![mpc_string("0o"), mpc_string("0O"), mpc_string("0")]),
            mpc_octdigits(),
        ],
        mpcf_strfold,
    )
}

pub fn mpc_number() -> MpcParser {
    mpc_or(vec![mpc_hex(), mpc_oct(), mpc_int()])
}

pub fn mpc_real() -> MpcParser {
    let exp = mpc_and(
        vec![mpc_oneof("eE"), mpc_maybe(mpc_oneof("+-")), mpc_digits()],
        mpcf_strfold,
    );
    let frac_with_opt_exp = mpc_and(
        vec![mpc_char('.'), mpc_digits(), mpc_maybe(exp.clone())],
        mpcf_strfold,
    );
    mpc_and(
        vec![
            mpc_maybe(mpc_oneof("+-")),
            mpc_digits(),
            mpc_or(vec![frac_with_opt_exp, exp]),
        ],
        mpcf_strfold,
    )
}

pub fn mpc_float() -> MpcParser {
    mpc_and(vec![mpc_real(), mpc_maybe(mpc_oneof("fF"))], mpcf_strfold)
}

pub fn mpc_escape_seq() -> MpcParser {
    mpc_and(vec![mpc_escape(), mpc_any()], mpcf_strfold)
}

fn mpc_delimited_lit_with(delim: char, escape: char) -> MpcParser {
    let esc_seq = mpc_and(vec![mpc_char(escape), mpc_any()], mpcf_strfold);
    let disallowed = format!("{delim}{escape}");
    mpc_and(
        vec![
            mpc_char(delim),
            mpc_many(mpc_or(vec![esc_seq, mpc_noneof(&disallowed)]), mpcf_strfold),
            mpc_char(delim),
        ],
        mpcf_strfold,
    )
}

fn mpc_delimited_lit(delim: char, disallowed: &str) -> MpcParser {
    mpc_and(
        vec![
            mpc_char(delim),
            mpc_many(mpc_or(vec![mpc_escape_seq(), mpc_noneof(disallowed)]), mpcf_strfold),
            mpc_char(delim),
        ],
        mpcf_strfold,
    )
}

/// Match a character literal with configurable quote and escape characters.
pub fn mpc_char_lit_with(quote: char, escape: char) -> MpcParser {
    let esc_seq = mpc_and(vec![mpc_char(escape), mpc_any()], mpcf_strfold);
    let disallowed = format!("{quote}{escape}");
    mpc_and(
        vec![
            mpc_char(quote),
            mpc_or(vec![esc_seq, mpc_noneof(&disallowed)]),
            mpc_char(quote),
        ],
        mpcf_strfold,
    )
}

/// Match a string literal with configurable quote and escape characters (e.g., `mpc_string_lit_with('"', '*')` for BCPL).
pub fn mpc_string_lit_with(quote: char, escape: char) -> MpcParser {
    mpc_delimited_lit_with(quote, escape)
}

pub fn mpc_char_lit() -> MpcParser {
    mpc_char_lit_with('\'', '\\')
}

pub fn mpc_string_lit() -> MpcParser {
    mpc_string_lit_with('"', '\\')
}

pub fn mpc_regex_lit() -> MpcParser {
    mpc_delimited_lit('/', "/\\")
}

pub fn mpc_ident() -> MpcParser {
    mpc_and(
        vec![
            mpc_or(vec![mpc_alpha(), mpc_underscore()]),
            mpc_many(mpc_or(vec![mpc_alphanum(), mpc_underscore()]), mpcf_strfold),
        ],
        mpcf_strfold,
    )
}

pub fn mpca_tag(parser: MpcParser, tag: &str) -> MpcParser {
    MpcParser {
        name: format!("tag:{}", tag),
        parser_type: MpcParserType::Tag(Box::new(parser), tag.to_string()),
    }
}

pub fn mpca_root(parser: MpcParser) -> MpcParser {
    MpcParser {
        name: "root".to_string(),
        parser_type: MpcParserType::Root(Box::new(parser)),
    }
}

/// Declaratively define recursive `mpc_new` parsers using a BNF-like grammar DSL.
///
/// Supported syntax:
/// - Rules: `name : alt1 | alt2 ;`
/// - Non-terminal reference: `<name>`
/// - Exact string literal: `'text'`
/// - Whitespace-trimmed symbol: `"text"`
/// - Character-class regex: `/[a-zA-Z_][a-zA-Z0-9_]*/`, `/[0-9]+/`, `/./`
/// - Grouping & quantifiers: `( ... )`, `*`, `+`, `?`
pub fn mpca_lang(grammar: &str, rules: &[(&str, &MpcParser)]) -> Result<(), MpcErr> {
    use std::collections::HashMap;
    let map: HashMap<&str, &MpcParser> = rules.iter().copied().collect();
    let mut parser = LangParser::new(grammar, &map);
    parser.parse_grammar()
}

/// Alias for `mpca_lang` (C `mpc` API parity).
pub fn mpca_lang_contents(grammar: &str, rules: &[(&str, &MpcParser)]) -> Result<(), MpcErr> {
    mpca_lang(grammar, rules)
}

struct LangParser<'a> {
    src: &'a str,
    pos: usize,
    rules: &'a std::collections::HashMap<&'a str, &'a MpcParser>,
}

impl<'a> LangParser<'a> {
    fn new(src: &'a str, rules: &'a std::collections::HashMap<&'a str, &'a MpcParser>) -> Self {
        Self { src, pos: 0, rules }
    }

    fn err(&self, msg: &str) -> MpcErr {
        let consumed = &self.src[..self.pos];
        let row = consumed.matches('\n').count() as i64;
        let col = consumed.rsplit('\n').next().map(|s| s.chars().count()).unwrap_or(0) as i64;
        MpcErr::new(
            MpcState {
                pos: self.pos as i64,
                row,
                col,
                term: 0,
            },
            vec![],
            msg.to_string(),
            self.peek().unwrap_or('\0'),
        )
    }

    fn peek(&self) -> Option<char> {
        self.src[self.pos..].chars().next()
    }

    fn advance(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.pos += c.len_utf8();
        Some(c)
    }

    fn skip_ws(&mut self) {
        while let Some(c) = self.peek() {
            if c.is_whitespace() {
                self.advance();
            } else if self.src[self.pos..].starts_with("//") {
                while let Some(ch) = self.advance() {
                    if ch == '\n' {
                        break;
                    }
                }
            } else {
                break;
            }
        }
    }

    fn parse_ident(&mut self) -> Result<String, MpcErr> {
        self.skip_ws();
        let start = self.pos;
        while let Some(c) = self.peek() {
            if c.is_ascii_alphanumeric() || c == '_' {
                self.advance();
            } else {
                break;
            }
        }
        if self.pos == start {
            return Err(self.err("expected rule name"));
        }
        Ok(self.src[start..self.pos].to_string())
    }

    fn parse_delimited(&mut self, delim: char) -> Result<String, MpcErr> {
        self.advance(); // consume opening delim
        let mut out = String::new();
        while let Some(c) = self.advance() {
            if c == delim {
                return Ok(out);
            } else if c == '\\' {
                if let Some(esc) = self.advance() {
                    match esc {
                        'n' => out.push('\n'),
                        't' => out.push('\t'),
                        'r' => out.push('\r'),
                        other => out.push(other),
                    }
                } else {
                    return Err(self.err("unterminated escape in literal"));
                }
            } else {
                out.push(c);
            }
        }
        Err(self.err("unterminated literal in grammar"))
    }

    fn parse_grammar(&mut self) -> Result<(), MpcErr> {
        loop {
            self.skip_ws();
            if self.pos >= self.src.len() {
                break;
            }
            let name = self.parse_ident()?;
            self.skip_ws();
            if self.advance() != Some(':') {
                return Err(self.err(&format!("expected ':' after rule '{name}'")));
            }
            let body = self.parse_alts()?;
            self.skip_ws();
            if self.advance() != Some(';') {
                return Err(self.err(&format!("expected ';' at end of rule '{name}'")));
            }
            let target = self
                .rules
                .get(name.as_str())
                .ok_or_else(|| self.err(&format!("unknown rule '{name}' not in rules table")))?;
            let tagged = mpca_tag(body, &name);
            mpc_define(target, tagged).map_err(|e| self.err(&e))?;
        }
        Ok(())
    }

    fn parse_alts(&mut self) -> Result<MpcParser, MpcErr> {
        let mut alts = vec![self.parse_seq()?];
        loop {
            self.skip_ws();
            if self.peek() == Some('|') {
                self.advance();
                alts.push(self.parse_seq()?);
            } else {
                break;
            }
        }
        Ok(if alts.len() == 1 {
            alts.into_iter().next().unwrap()
        } else {
            mpc_or(alts)
        })
    }

    fn parse_seq(&mut self) -> Result<MpcParser, MpcErr> {
        let mut items = Vec::new();
        loop {
            self.skip_ws();
            match self.peek() {
                None | Some('|') | Some(';') | Some(')') => break,
                _ => items.push(self.parse_quantified()?),
            }
        }
        if items.is_empty() {
            return Err(self.err("empty alternative in grammar"));
        }
        Ok(if items.len() == 1 {
            items.into_iter().next().unwrap()
        } else {
            mpc_and(items, mpcf_fold_ast)
        })
    }

    fn parse_quantified(&mut self) -> Result<MpcParser, MpcErr> {
        let mut p = self.parse_atom()?;
        self.skip_ws();
        match self.peek() {
            Some('*') => {
                self.advance();
                p = mpc_many(p, mpcf_fold_ast);
            }
            Some('+') => {
                self.advance();
                p = mpc_many1(p, mpcf_fold_ast);
            }
            Some('?') => {
                self.advance();
                p = mpc_maybe(p);
            }
            _ => {}
        }
        Ok(p)
    }

    fn parse_atom(&mut self) -> Result<MpcParser, MpcErr> {
        self.skip_ws();
        match self.peek() {
            Some('<') => {
                self.advance();
                let rname = self.parse_ident()?;
                self.skip_ws();
                if self.advance() != Some('>') {
                    return Err(self.err("expected '>' after rule reference"));
                }
                let target = self
                    .rules
                    .get(rname.as_str())
                    .ok_or_else(|| self.err(&format!("undefined rule reference '<{rname}>'")))?;
                Ok((*target).clone())
            }
            Some('\'') => {
                let s = self.parse_delimited('\'')?;
                Ok(mpc_string(&s))
            }
            Some('"') => {
                let s = self.parse_delimited('"')?;
                Ok(mpc_sym(&s))
            }
            Some('/') => {
                let pat = self.parse_delimited('/')?;
                compile_mini_regex(&pat).map_err(|e| self.err(&e))
            }
            Some('(') => {
                self.advance();
                let inner = self.parse_alts()?;
                self.skip_ws();
                if self.advance() != Some(')') {
                    return Err(self.err("expected ')' in grammar group"));
                }
                Ok(inner)
            }
            other => Err(self.err(&format!("unexpected token {other:?} in grammar"))),
        }
    }
}

fn compile_mini_regex(pat: &str) -> Result<MpcParser, String> {
    let chars: Vec<char> = pat.chars().collect();
    let mut i = 0usize;
    let mut seq = Vec::new();
    while i < chars.len() {
        let atom = if chars[i] == '[' {
            i += 1;
            let mut neg = false;
            if i < chars.len() && chars[i] == '^' {
                neg = true;
                i += 1;
            }
            let mut class_chars = Vec::new();
            let mut ranges = Vec::new();
            while i < chars.len() && chars[i] != ']' {
                if i + 2 < chars.len() && chars[i + 1] == '-' && chars[i + 2] != ']' {
                    ranges.push((chars[i], chars[i + 2]));
                    i += 3;
                } else {
                    class_chars.push(chars[i]);
                    i += 1;
                }
            }
            if i >= chars.len() || chars[i] != ']' {
                return Err("unclosed '[' in regex".to_string());
            }
            i += 1;
            let mut alts = Vec::new();
            for (a, b) in ranges {
                alts.push(mpc_range(a, b));
            }
            if !class_chars.is_empty() {
                let s: String = class_chars.into_iter().collect();
                alts.push(mpc_oneof(&s));
            }
            let p = if alts.len() == 1 {
                alts.into_iter().next().unwrap()
            } else {
                mpc_or(alts)
            };
            if neg {
                let mut disallowed = String::new();
                // Simple negated oneof fallback for common [^...] patterns
                for c in pat.chars() {
                    disallowed.push(c);
                }
                mpc_and(vec![mpc_not(p), mpc_any()], mpcf_snd)
            } else {
                p
            }
        } else if chars[i] == '.' {
            i += 1;
            mpc_any()
        } else {
            let c = chars[i];
            i += 1;
            mpc_char(c)
        };
        if i < chars.len() {
            match chars[i] {
                '*' => {
                    i += 1;
                    seq.push(mpc_many(atom, mpcf_strfold));
                    continue;
                }
                '+' => {
                    i += 1;
                    seq.push(mpc_many1(atom, mpcf_strfold));
                    continue;
                }
                '?' => {
                    i += 1;
                    seq.push(mpc_maybe(atom));
                    continue;
                }
                _ => {}
            }
        }
        seq.push(atom);
    }
    Ok(mpc_tok(if seq.len() == 1 {
        seq.into_iter().next().unwrap()
    } else {
        mpc_and(seq, mpcf_strfold)
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lift_answer() -> MpcVal {
        Box::new(42_i32)
    }

    #[test]
    fn basic_char_any_range_oneof_primitives() {
        let mut input = MpcInput::new("test", "a5x");
        assert_eq!(
            mpc_any()
                .parse(&mut input)
                .expect_ok_str(),
            Some("a")
        );
        assert_eq!(
            mpc_range('0', '9')
                .parse(&mut input)
                .expect_ok_str(),
            Some("5")
        );
        assert_eq!(
            mpc_oneof("xyz")
                .parse(&mut input)
                .expect_ok_str(),
            Some("x")
        );
        assert!(matches!(mpc_any().parse(&mut input), MpcResult::Err(_)));

        assert_eq!(
            mpc_parse("test", "z", &mpc_char('z')).expect_ok_str(),
            Some("z")
        );
        assert!(matches!(mpc_parse("test", "a", &mpc_char('z')), MpcResult::Err(_)));
    }

    #[test]
    fn noneof_matches_char_and_fails_at_end_of_input() {
        let parser = mpc_noneof("abc");
        assert_eq!(mpc_parse("test", "z", &parser).expect_ok_str(), Some("z"));
        assert!(matches!(mpc_parse("test", "a", &parser), MpcResult::Err(_)));
        assert!(matches!(mpc_parse("test", "", &parser), MpcResult::Err(_)));
    }

    #[test]
    fn satisfy_failure_does_not_advance_input() {
        let parser = mpc_satisfy(|c| c.is_ascii_digit());
        let mut input = MpcInput::new("test", "abc");

        let res = parser.parse(&mut input);
        assert!(matches!(res, MpcResult::Err(_)));
        assert_eq!(input.pos, 0);
        assert_eq!(input.state.col, 0);
        assert_eq!(mpc_parse("test", "7", &parser).expect_ok_str(), Some("7"));
    }

    #[test]
    fn string_partial_match_backtracks() {
        let parser = mpc_string("hello");
        let mut input = MpcInput::new("test", "hel");

        let res = parser.parse(&mut input);
        assert!(matches!(res, MpcResult::Err(_)));
        assert_eq!(input.pos, 0);
        assert_eq!(input.state.pos, 0);
        assert_eq!(input.remaining(), "hel");

        assert_eq!(
            mpc_parse("test", "hello!", &parser).expect_ok_str(),
            Some("hello")
        );
    }

    #[test]
    fn control_parsers_pass_fail_lift_and_state() {
        assert!(matches!(mpc_parse("test", "abc", &mpc_pass()), MpcResult::Ok(_)));
        assert!(matches!(mpc_parse("test", "abc", &mpc_fail("boom")), MpcResult::Err(_)));

        match mpc_parse("test", "", &mpc_lift(lift_answer)) {
            MpcResult::Ok(v) => assert_eq!(v.downcast_ref::<i32>(), Some(&42)),
            MpcResult::Err(e) => panic!("unexpected err: {}", e.failure),
        }

        match mpc_parse("test", "", &mpc_lift_val(lift_answer)) {
            MpcResult::Ok(v) => assert_eq!(v.downcast_ref::<i32>(), Some(&42)),
            MpcResult::Err(e) => panic!("unexpected err: {}", e.failure),
        }

        let mut input = MpcInput::new("test", "ab");
        let _ = mpc_char('a').parse(&mut input);
        match mpc_state().parse(&mut input) {
            MpcResult::Ok(v) => {
                let st = v.downcast_ref::<MpcState>().copied();
                assert_eq!(st.map(|s| (s.pos, s.col)), Some((1, 1)));
            }
            MpcResult::Err(e) => panic!("unexpected err: {}", e.failure),
        }
    }

    #[test]
    fn or_backtracks_after_partial_branch_failure() {
        let parser = mpc_or(vec![mpc_string("abc"), mpc_string("abd")]);
        assert_eq!(mpc_parse("test", "abd", &parser).expect_ok_str(), Some("abd"));
    }

    #[test]
    fn many_and_many1_handle_repetitions_and_zero_width_guard() {
        let zero_width = mpc_many(mpc_pass(), mpcf_strfold);
        assert_eq!(mpc_parse("test", "abc", &zero_width).expect_ok_str(), Some(""));

        let zero_width_1 = mpc_many1(mpc_pass(), mpcf_strfold);
        assert_eq!(mpc_parse("test", "abc", &zero_width_1).expect_ok_str(), Some(""));

        let letters = mpc_many1(mpc_alpha(), mpcf_strfold);
        assert_eq!(mpc_parse("test", "hi1", &letters).expect_ok_str(), Some("hi"));
        assert!(matches!(mpc_parse("test", "1", &letters), MpcResult::Err(_)));
    }

    #[test]
    fn sepby_and_sepby1_backtrack_trailing_separator() {
        let parser = mpc_sepby(mpc_digits(), mpc_char(','), mpcf_strfold);
        let mut input = MpcInput::new("test", "12,34,");
        assert_eq!(parser.parse(&mut input).expect_ok_str(), Some("1234"));
        assert_eq!(input.remaining(), ",");

        assert_eq!(mpc_parse("test", "", &parser).expect_ok_str(), Some(""));

        let parser1 = mpc_sepby1(mpc_digits(), mpc_char(','), mpcf_strfold);
        let mut input1 = MpcInput::new("test", "9,");
        assert_eq!(parser1.parse(&mut input1).expect_ok_str(), Some("9"));
        assert_eq!(input1.remaining(), ",");
        assert!(matches!(mpc_parse("test", "", &parser1), MpcResult::Err(_)));
    }

    #[test]
    fn fold_functions_and_character_utilities() {
        let fst_parser = mpc_and(vec![mpc_char('a'), mpc_char('b')], mpcf_fst);
        assert_eq!(mpc_parse("test", "ab", &fst_parser).expect_ok_str(), Some("a"));

        let null_parser = mpc_and(vec![mpc_char('a'), mpc_char('b')], mpcf_null);
        match mpc_parse("test", "ab", &null_parser) {
            MpcResult::Ok(v) => assert!(v.is::<()>()),
            MpcResult::Err(e) => panic!("unexpected err: {}", e.failure),
        }

        assert_eq!(mpc_parse("test", "019", &mpc_digits()).expect_ok_str(), Some("019"));
        assert_eq!(mpc_parse("test", "1aF9", &mpc_hexdigits()).expect_ok_str(), Some("1aF9"));
        assert_eq!(mpc_parse("test", "0758", &mpc_octdigits()).expect_ok_str(), Some("075"));
        assert_eq!(
            mpc_parse("test", "a1B", &mpc_many1(mpc_alphanum(), mpcf_strfold)).expect_ok_str(),
            Some("a1B")
        );
        assert_eq!(
            mpc_parse("test", " \t\nx", &mpc_whitespaces()).expect_ok_str(),
            Some(" \t\n")
        );
    }

    #[test]
    fn utf8_input_tracks_row_col_and_byte_pos() {
        let parser = mpc_many(mpc_any(), mpcf_strfold);
        let mut input = MpcInput::new("test", "a\né");

        assert_eq!(parser.parse(&mut input).expect_ok_str(), Some("a\né"));
        assert_eq!(input.state.pos, 3);
        assert_eq!(input.state.row, 1);
        assert_eq!(input.state.col, 1);
        assert_eq!(input.pos, "a\né".len());
    }

    // --- Sprint 4 (US-04 & US-05) TDD Specifications ---

    #[test]
    fn soi_anchor_matches_only_at_start_of_input() {
        let mut input = MpcInput::new("test", "ab");
        assert!(matches!(mpc_soi().parse(&mut input), MpcResult::Ok(_)));

        let _ = mpc_char('a').parse(&mut input);
        assert!(matches!(mpc_soi().parse(&mut input), MpcResult::Err(_)));
    }

    #[test]
    fn eoi_anchor_matches_only_at_end_of_input() {
        let parser = mpc_and(vec![mpc_digits(), mpc_eoi()], mpcf_fst);
        assert_eq!(mpc_parse("test", "123", &parser).expect_ok_str(), Some("123"));
        assert!(matches!(mpc_parse("test", "123abc", &parser), MpcResult::Err(_)));
    }

    #[test]
    fn boundary_newline_anchor_checks_non_word_transitions() {
        let mut input_space = MpcInput::new("test", " hello");
        assert!(matches!(mpc_boundary_newline().parse(&mut input_space), MpcResult::Ok(_)));

        let mut input_word = MpcInput::new("test", "hello");
        assert!(matches!(mpc_boundary_newline().parse(&mut input_word), MpcResult::Err(_)));

        let mut input_mid = MpcInput::new("test", "  a");
        let _ = mpc_char(' ').parse(&mut input_mid);
        assert!(matches!(mpc_boundary_newline().parse(&mut input_mid), MpcResult::Ok(_)));
        let _ = mpc_char(' ').parse(&mut input_mid);
        assert!(matches!(mpc_boundary_newline().parse(&mut input_mid), MpcResult::Err(_)));
    }

    #[test]
    fn and_restores_input_state_when_later_parser_fails() {
        let parser = mpc_and(vec![mpc_char('a'), mpc_char('b')], mpcf_strfold);
        let mut input = MpcInput::new("test", "ax");

        let res = parser.parse(&mut input);
        assert!(matches!(res, MpcResult::Err(_)));
        assert_eq!(input.pos, 0);
        assert_eq!(input.state.pos, 0);
        assert_eq!(input.state.col, 0);
        assert_eq!(input.remaining(), "ax");
    }

    #[test]
    fn count_restores_input_state_when_later_iteration_fails() {
        let parser = mpc_count(3, mpc_char('a'), mpcf_strfold);
        let mut input = MpcInput::new("test", "aab");

        let res = parser.parse(&mut input);
        assert!(matches!(res, MpcResult::Err(_)));
        assert_eq!(input.pos, 0);
        assert_eq!(input.state.pos, 0);
        assert_eq!(input.state.col, 0);
        assert_eq!(input.remaining(), "aab");
    }

    // --- Sprint 5 (US-07) Token, Literal & Maybe Combinator Tests ---

    #[test]
    fn int_hex_oct_and_number_parsers() {
        assert_eq!(mpc_parse("test", "42", &mpc_int()).expect_ok_str(), Some("42"));
        assert_eq!(mpc_parse("test", "-42", &mpc_int()).expect_ok_str(), Some("-42"));
        assert_eq!(mpc_parse("test", "+7", &mpc_int()).expect_ok_str(), Some("+7"));

        let mut bad_int = MpcInput::new("test", "-abc");
        assert!(matches!(mpc_int().parse(&mut bad_int), MpcResult::Err(_)));
        assert_eq!(bad_int.pos, 0);

        assert_eq!(mpc_parse("test", "0x1aF", &mpc_hex()).expect_ok_str(), Some("0x1aF"));
        assert_eq!(mpc_parse("test", "0XFF", &mpc_hex()).expect_ok_str(), Some("0XFF"));
        let mut bad_hex = MpcInput::new("test", "0xzz");
        assert!(matches!(mpc_hex().parse(&mut bad_hex), MpcResult::Err(_)));
        assert_eq!(bad_hex.pos, 0);

        assert_eq!(mpc_parse("test", "0o755", &mpc_oct()).expect_ok_str(), Some("0o755"));
        assert_eq!(mpc_parse("test", "0O12", &mpc_oct()).expect_ok_str(), Some("0O12"));
        assert_eq!(mpc_parse("test", "0755", &mpc_oct()).expect_ok_str(), Some("0755"));

        assert_eq!(mpc_parse("test", "0x1aF", &mpc_number()).expect_ok_str(), Some("0x1aF"));
        assert_eq!(mpc_parse("test", "0o755", &mpc_number()).expect_ok_str(), Some("0o755"));
        assert_eq!(mpc_parse("test", "-99", &mpc_number()).expect_ok_str(), Some("-99"));
        assert_eq!(mpc_parse("test", "0", &mpc_number()).expect_ok_str(), Some("0"));
    }

    #[test]
    fn real_and_float_parsers() {
        assert_eq!(mpc_parse("test", "3.14", &mpc_real()).expect_ok_str(), Some("3.14"));
        assert_eq!(mpc_parse("test", "-0.5", &mpc_real()).expect_ok_str(), Some("-0.5"));
        assert_eq!(mpc_parse("test", "2.5e-3", &mpc_real()).expect_ok_str(), Some("2.5e-3"));
        assert_eq!(mpc_parse("test", "1e10", &mpc_real()).expect_ok_str(), Some("1e10"));
        assert!(matches!(mpc_parse("test", "42", &mpc_real()), MpcResult::Err(_)));

        let mut bad_real = MpcInput::new("test", "3.x");
        assert!(matches!(mpc_real().parse(&mut bad_real), MpcResult::Err(_)));
        assert_eq!(bad_real.pos, 0);

        assert_eq!(mpc_parse("test", "3.14f", &mpc_float()).expect_ok_str(), Some("3.14f"));
        assert_eq!(mpc_parse("test", "2.0F", &mpc_float()).expect_ok_str(), Some("2.0F"));
        assert_eq!(mpc_parse("test", "2.0", &mpc_float()).expect_ok_str(), Some("2.0"));
    }

    #[test]
    fn char_string_and_regex_literal_parsers() {
        assert_eq!(mpc_parse("test", "'a'", &mpc_char_lit()).expect_ok_str(), Some("'a'"));
        assert_eq!(mpc_parse("test", "'\\n'", &mpc_char_lit()).expect_ok_str(), Some("'\\n'"));
        assert_eq!(mpc_parse("test", "'\\''", &mpc_char_lit()).expect_ok_str(), Some("'\\''"));

        assert_eq!(mpc_parse("test", "\"hello\"", &mpc_string_lit()).expect_ok_str(), Some("\"hello\""));
        assert_eq!(mpc_parse("test", "\"\"", &mpc_string_lit()).expect_ok_str(), Some("\"\""));
        assert_eq!(
            mpc_parse("test", "\"a\\\"b\\n\"", &mpc_string_lit()).expect_ok_str(),
            Some("\"a\\\"b\\n\"")
        );

        let mut unterminated_str = MpcInput::new("test", "\"hello");
        assert!(matches!(mpc_string_lit().parse(&mut unterminated_str), MpcResult::Err(_)));
        assert_eq!(unterminated_str.pos, 0);

        assert_eq!(mpc_parse("test", "/[a-z]+/", &mpc_regex_lit()).expect_ok_str(), Some("/[a-z]+/"));
        assert_eq!(mpc_parse("test", "/a\\/b/", &mpc_regex_lit()).expect_ok_str(), Some("/a\\/b/"));

        let mut unterminated_re = MpcInput::new("test", "/abc");
        assert!(matches!(mpc_regex_lit().parse(&mut unterminated_re), MpcResult::Err(_)));
        assert_eq!(unterminated_re.pos, 0);
    }

    #[test]
    fn ident_and_maybe_parsers() {
        assert_eq!(mpc_parse("test", "foo_bar123", &mpc_ident()).expect_ok_str(), Some("foo_bar123"));
        assert_eq!(mpc_parse("test", "_temp", &mpc_ident()).expect_ok_str(), Some("_temp"));
        assert!(matches!(mpc_parse("test", "1abc", &mpc_ident()), MpcResult::Err(_)));

        let opt_sign = mpc_maybe(mpc_char('-'));
        let cloned = opt_sign.clone();
        assert_eq!(
            mpc_parse("test", "-5", &mpc_and(vec![opt_sign, mpc_digits()], mpcf_strfold)).expect_ok_str(),
            Some("-5")
        );
        assert_eq!(
            mpc_parse("test", "5", &mpc_and(vec![cloned, mpc_digits()], mpcf_strfold)).expect_ok_str(),
            Some("5")
        );
    }

    // --- Sprint 6 (US-08) Recursive AST & Formatted Error Tests ---

    #[test]
    fn ast_tag_root_and_fold_ast_build_hierarchy() {
        let number = mpca_tag(mpc_digits(), "number");
        let op = mpca_tag(mpc_oneof("+-"), "op");
        let expr = mpca_root(mpca_tag(
            mpc_and(vec![number.clone(), op, number], mpcf_fold_ast),
            "expr",
        ));

        match mpc_parse("calc.mpc", "12+34", &expr) {
            MpcResult::Ok(val) => {
                let ast = val.downcast_ref::<MpcAst>().expect("expected MpcAst");
                assert_eq!(ast.tag, ">|expr");
                assert_eq!(ast.children_num, 3);
                assert_eq!(ast.children[0].tag, "number");
                assert_eq!(ast.children[0].contents, "12");
                assert_eq!(ast.children[1].tag, "op");
                assert_eq!(ast.children[1].contents, "+");
                assert_eq!(ast.children[2].tag, "number");
                assert_eq!(ast.children[2].contents, "34");
            }
            MpcResult::Err(err) => panic!("unexpected err: {}", err),
        }
    }

    #[test]
    fn error_display_and_filename_propagation() {
        let parser = mpc_and(vec![mpc_digits(), mpc_eoi()], mpcf_fst);
        match mpc_parse("calc.mpc", "12x", &parser) {
            MpcResult::Err(err) => {
                assert_eq!(err.filename, "calc.mpc");
                let msg = err.to_string();
                assert!(msg.contains("calc.mpc:1:3: error:"));
                assert!(msg.contains("expected eoi"));
                assert!(msg.contains("received 'x'"));
            }
            MpcResult::Ok(_) => panic!("expected parse error"),
        }
    }

    #[test]
    fn ast_records_start_and_end_state_spans() {
        let num = mpca_tag(mpc_digits(), "num");
        let op = mpca_tag(mpc_oneof("+-"), "op");
        let expr = mpca_root(mpca_tag(mpc_and(vec![num.clone(), op, num], mpcf_fold_ast), "expr"));
        match mpc_parse("span.mpc", "12+345", &expr) {
            MpcResult::Ok(val) => {
                let ast = val.downcast_ref::<MpcAst>().unwrap();
                let (s, e) = ast.span();
                assert_eq!((s.pos, s.row, s.col), (0, 0, 0));
                assert_eq!((e.pos, e.row, e.col), (6, 0, 6));
                assert_eq!(ast.children[2].state.pos, 3);
                assert_eq!(ast.children[2].end_state.pos, 6);
            }
            MpcResult::Err(e) => panic!("unexpected err: {e}"),
        }
    }

    #[test]
    fn parse_prefix_returns_consumed_span_and_remaining_slice() {
        let m = mpc_parse_prefix("lex.cpl", "§123\nnext", &mpc_char('§')).unwrap();
        assert_eq!(m.val.downcast_ref::<String>().unwrap(), "§");
        assert_eq!((m.start.pos, m.start.row, m.start.col), (0, 0, 0));
        assert_eq!((m.end.pos, m.end.row, m.end.col), (1, 0, 1));
        assert_eq!(m.rest, "123\nnext");

        let m2 = mpc_parse_prefix("lex.cpl", m.rest, &mpc_digits()).unwrap();
        assert_eq!(m2.val.downcast_ref::<String>().unwrap(), "123");
        assert_eq!(m2.rest, "\nnext");
    }

    #[test]
    fn tok_sym_between_and_negative_lookahead_not() {
        let kw_or = mpc_and(
            vec![mpc_string("or"), mpc_not(mpc_or(vec![mpc_alphanum(), mpc_underscore()]))],
            mpcf_fst,
        );
        assert_eq!(mpc_parse("kw", "or ", &mpc_tok(kw_or.clone())).expect_ok_str(), Some("or"));
        assert!(matches!(mpc_parse("kw", "order", &kw_or), MpcResult::Err(_)));

        let blk = mpc_between(mpc_sym("$("), mpc_sym("$)"), mpc_tok(mpc_ident()));
        assert_eq!(mpc_parse("blk", " $(  valof_x  $) ", &blk).expect_ok_str(), Some("valof_x"));
    }

    #[test]
    fn comment_and_trivia_skipping_combinators() {
        let trivia = mpc_trivia(vec![
            mpc_line_comment("||"),
            mpc_line_comment("!"),
            mpc_block_comment("/*", "*/"),
        ]);
        let tok_id = mpc_tok_with(mpc_ident(), trivia.clone());
        let src = "  ! cpl comment\n /* multi\nline */ || eol\n  valof";
        assert_eq!(mpc_parse("c", src, &tok_id).expect_ok_str(), Some("valof"));

        // EOF-terminated line comment
        let eof_src = "  x || trailing eof";
        let m = mpc_parse_prefix("c", eof_src, &tok_id).unwrap();
        assert_eq!(m.val.downcast_ref::<String>().unwrap(), "x");
        assert_eq!(m.rest, "");

        // Unterminated block comment fails
        assert!(matches!(
            mpc_parse("c", "/* unterminated", &mpc_block_comment("/*", "*/")),
            MpcResult::Err(_)
        ));
    }

    #[test]
    fn typed_parser_and_closure_folds() {
        let offset = 10_i64;
        let num_p = mpc_apply(mpc_digits(), move |v| {
            let s = v.downcast::<String>().unwrap();
            Box::new(s.parse::<i64>().unwrap() + offset)
        });
        match mpc_parse("t", "32", &num_p) {
            MpcResult::Ok(v) => assert_eq!(*v.downcast_ref::<i64>().unwrap(), 42),
            MpcResult::Err(e) => panic!("unexpected err: {e}"),
        }

        let pair_p = mpc_and_fn(vec![mpc_digits(), mpc_char(':'), mpc_digits()], move |_n, xs| {
            let a = xs[0].downcast_ref::<String>().unwrap().parse::<i64>().unwrap();
            let b = xs[2].downcast_ref::<String>().unwrap().parse::<i64>().unwrap();
            Box::new(a + b + offset)
        });
        assert_eq!(*match mpc_parse("t", "3:4", &pair_p) {
            MpcResult::Ok(v) => v.downcast::<i64>().unwrap(),
            MpcResult::Err(e) => panic!("{e}"),
        }, 17);

        let typed_int = TypedParser::<String>::from_mpc(mpc_tok(mpc_digits()))
            .map(|s| s.parse::<i64>().unwrap());
        let typed_pair = typed_int.clone().and(
            TypedParser::<String>::from_mpc(mpc_sym("+")).and(typed_int),
        ).map(|(a, (_, b))| a + b);
        assert_eq!(typed_pair.parse("t", " 12 + 30 ").unwrap(), 42);
    }

    #[test]
    fn recursive_grammars_with_mpc_new_and_mpc_define() {
        // Mutually recursive: expr -> term (('+' | '-') term)* ; term -> '(' expr ')' | digits
        let expr = mpc_new("expr");
        let term = mpc_new("term");

        let parens = mpc_between(mpc_sym("("), mpc_sym(")"), expr.clone());
        mpc_define(&term, mpc_or(vec![parens, mpc_tok(mpc_digits())])).unwrap();
        let rest = mpc_many(
            mpc_and(vec![mpc_or(vec![mpc_sym("+"), mpc_sym("-")]), term.clone()], mpcf_strfold),
            mpcf_strfold,
        );
        mpc_define(&expr, mpc_and(vec![term.clone(), rest], mpcf_strfold)).unwrap();

        let full = mpc_and(vec![expr.clone(), mpc_eoi()], mpcf_fst);
        assert_eq!(mpc_parse("rec", "((12 + 34) - 5)", &full).expect_ok_str(), Some("12+34-5"));

        // Unbound mpc_new returns descriptive error
        let unbound = mpc_new("missing");
        assert!(matches!(mpc_parse("rec", "x", &unbound), MpcResult::Err(_)));
    }

    #[test]
    fn mpca_lang_parses_recursive_expression_grammar_and_reports_errors() {
        let number = mpc_new("number");
        let factor = mpc_new("factor");
        let expr = mpc_new("expr");
        let calc = mpc_new("calc");

        mpca_lang(
            r#"
            number : /[0-9]+/ ;
            factor : "(" <expr> ")" | <number> ;
            expr   : <factor> (("+" | "-") <factor>)* ;
            calc   : <expr> ;
            "#,
            &[
                ("number", &number),
                ("factor", &factor),
                ("expr", &expr),
                ("calc", &calc),
            ],
        )
        .unwrap();

        let full = mpca_root(mpc_and(vec![calc.clone(), mpc_eoi()], mpcf_fst));
        match mpc_parse("calc.mpc", "12 + (34 - 5)", &full) {
            MpcResult::Ok(val) => {
                let ast = val.downcast_ref::<MpcAst>().unwrap();
                assert!(ast.tag.contains("calc"));
            }
            MpcResult::Err(e) => panic!("unexpected err: {e}"),
        }

        let bad = mpca_lang("broken : <missing> ;", &[("broken", &mpc_new("broken"))]);
        assert!(bad.is_err());
    }

    #[test]
    fn case_insensitive_string_and_keyword_combinators() {
        assert_eq!(mpc_parse("k", "ValOf", &mpc_istring("valof")).expect_ok_str(), Some("ValOf"));
        assert_eq!(mpc_parse("k", "let ", &mpc_keyword("let")).expect_ok_str(), Some("let"));
        assert!(matches!(mpc_parse("k", "letter", &mpc_keyword("let")), MpcResult::Err(_)));
        assert_eq!(mpc_parse("k", "SwItChOn ", &mpc_ikeyword("SWITCHON")).expect_ok_str(), Some("SwItChOn"));
        assert!(matches!(mpc_parse("k", "switchon2", &mpc_ikeyword("SWITCHON")), MpcResult::Err(_)));
    }

    #[test]
    fn configurable_escape_string_and_char_literals() {
        let bcpl_str = mpc_string_lit_with('"', '*');
        assert_eq!(
            mpc_parse("b", "\"hello*N*\"world*\"**\"", &bcpl_str).expect_ok_str(),
            Some("\"hello*N*\"world*\"**\"")
        );
        let bcpl_ch = mpc_char_lit_with('\'', '*');
        assert_eq!(mpc_parse("b", "'*N'", &bcpl_ch).expect_ok_str(), Some("'*N'"));
    }

    #[test]
    fn streaming_parse_input_preserves_multiline_cursor() {
        let mut input = MpcInput::new("stream.b", "LET\n  x");
        let m1 = mpc_parse_input(&mut input, &mpc_ident()).unwrap();
        assert_eq!(m1.val.downcast_ref::<String>().unwrap(), "LET");
        assert_eq!((m1.start.row, m1.start.col), (0, 0));
        assert_eq!((m1.end.row, m1.end.col), (0, 3));

        let _ = mpc_parse_input(&mut input, &mpc_whitespaces()).unwrap();
        let m2 = mpc_parse_input(&mut input, &mpc_ident()).unwrap();
        assert_eq!(m2.val.downcast_ref::<String>().unwrap(), "x");
        assert_eq!((m2.start.row, m2.start.col), (1, 2));
        assert_eq!((m2.end.row, m2.end.col), (1, 3));
    }

    #[test]
    fn cut_and_expect_prevent_backtracking_on_fatal_errors() {
        let trivia = mpc_trivia(vec![mpc_line_comment("//"), mpc_block_comment("/*", "*/")]);
        match mpc_parse("b", "  /* unterminated", &trivia) {
            MpcResult::Err(e) => {
                assert!(e.fatal);
                assert!(e.failure.contains("unterminated block comment"));
            }
            MpcResult::Ok(_) => panic!("expected fatal block comment error"),
        }

        let alt = mpc_or(vec![
            mpc_and(vec![mpc_string("let"), mpc_expect(mpc_sym("="), "expected '=' after let")], mpcf_fst),
            mpc_string("let"),
        ]);
        match mpc_parse("b", "let x", &alt) {
            MpcResult::Err(e) => {
                assert!(e.fatal);
                assert_eq!(e.failure, "expected '=' after let");
            }
            MpcResult::Ok(_) => panic!("expected fatal cut error"),
        }
    }

    #[test]
    fn pratt_expression_parser_handles_precedence_and_associativity() {
        let atom = TypedParser::<String>::from_mpc(mpc_tok(mpc_digits()))
            .map(|s| s.parse::<i64>().unwrap());
        let expr = PrattParser::new(atom)
            .prefix(mpc_sym("-"), 5, |x| -x)
            .postfix(mpc_sym("!"), 6, |x| x * 10)
            .infix_left(mpc_sym("+"), 1, |a, b| a + b)
            .infix_left(mpc_sym("*"), 2, |a, b| a * b)
            .infix_right(mpc_sym("^"), 3, |a, b| a.pow(b as u32))
            .build();

        assert_eq!(expr.parse("p", "1 + 2 * 3").unwrap(), 7);
        assert_eq!(expr.parse("p", "2 ^ 3 ^ 2").unwrap(), 512);
        assert_eq!(expr.parse("p", "-3! + 5").unwrap(), -25);
    }

    #[test]
    fn uint_bin_and_custom_radix_parsers() {
        assert_eq!(mpc_parse("u", "42", &mpc_uint()).expect_ok_str(), Some("42"));
        assert!(matches!(mpc_parse("u", "-42", &mpc_uint()), MpcResult::Err(_)));
        assert_eq!(mpc_parse("b", "0b1010", &mpc_bin()).expect_ok_str(), Some("0b1010"));
        assert_eq!(mpc_parse("h", "#XFF0a", &mpc_radix("#X", 16)).expect_ok_str(), Some("#XFF0a"));
        assert_eq!(mpc_parse("o", "#755", &mpc_radix("#", 8)).expect_ok_str(), Some("#755"));
    }

    trait ExpectOkStr {
        fn expect_ok_str(&self) -> Option<&str>;
    }

    impl ExpectOkStr for MpcResult {
        fn expect_ok_str(&self) -> Option<&str> {
            match self {
                MpcResult::Ok(val) => val.downcast_ref::<String>().map(String::as_str),
                MpcResult::Err(_) => None,
            }
        }
    }
}
