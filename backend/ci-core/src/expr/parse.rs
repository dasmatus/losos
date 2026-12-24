//! Tokens to a tree. Property access is `.`, `[...]` and the `.*` filter;
//! then `!`, comparisons, `==`/`!=`, `&&` and `||`, each binding looser than
//! the one before.

use super::lex::{Lexer, Tok};
use super::loose::Loose;
use super::node::Node;
use alloc::boxed::Box;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use serde_json::Value;

/// Reads the tokens once, one method per level of binding.
pub(super) struct Parser {
    toks: Vec<Tok>,
    at: usize,
}

impl Parser {
    /// The tree of `src`, or what is wrong with it.
    pub(super) fn parse(src: &str) -> Result<Node, String> {
        let mut parser = Parser {
            toks: Lexer::lex(src)?,
            at: 0,
        };
        let node = parser.or()?;
        if let Some(extra) = parser.peek() {
            return Err(format!("unexpected {extra:?}"));
        }
        Ok(node)
    }

    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.at)
    }

    fn next(&mut self) -> Option<Tok> {
        let tok = self.toks.get(self.at).cloned();
        self.at += 1;
        tok
    }

    fn expect(&mut self, wanted: &Tok) -> Result<(), String> {
        match self.next() {
            Some(got) if got == *wanted => Ok(()),
            got => Err(format!("expected {wanted:?}, found {got:?}")),
        }
    }

    fn or(&mut self) -> Result<Node, String> {
        let mut left = self.and()?;
        while self.peek() == Some(&Tok::Op("||")) {
            self.at += 1;
            left = Node::Bin("||", Box::new(left), Box::new(self.and()?));
        }
        Ok(left)
    }

    fn and(&mut self) -> Result<Node, String> {
        let mut left = self.equality()?;
        while self.peek() == Some(&Tok::Op("&&")) {
            self.at += 1;
            left = Node::Bin("&&", Box::new(left), Box::new(self.equality()?));
        }
        Ok(left)
    }

    fn equality(&mut self) -> Result<Node, String> {
        let mut left = self.comparison()?;
        while let Some(Tok::Op(op @ ("==" | "!="))) = self.peek().cloned() {
            self.at += 1;
            left = Node::Bin(op, Box::new(left), Box::new(self.comparison()?));
        }
        Ok(left)
    }

    fn comparison(&mut self) -> Result<Node, String> {
        let mut left = self.unary()?;
        while let Some(Tok::Op(op @ ("<" | "<=" | ">" | ">="))) = self.peek().cloned() {
            self.at += 1;
            left = Node::Bin(op, Box::new(left), Box::new(self.unary()?));
        }
        Ok(left)
    }

    fn unary(&mut self) -> Result<Node, String> {
        if self.peek() == Some(&Tok::Not) {
            self.at += 1;
            return Ok(Node::Not(Box::new(self.unary()?)));
        }
        self.postfix()
    }

    fn postfix(&mut self) -> Result<Node, String> {
        let mut node = self.primary()?;
        loop {
            match self.peek() {
                Some(Tok::Dot) => {
                    self.at += 1;
                    node = self.property(node)?;
                }
                Some(Tok::LBracket) => {
                    self.at += 1;
                    node = self.index(node)?;
                }
                _ => return Ok(node),
            }
        }
    }

    /// What follows a `.`.
    fn property(&mut self, base: Node) -> Result<Node, String> {
        let base = Box::new(base);
        Ok(match self.next() {
            Some(Tok::Ident(name)) => Node::Prop(base, name),
            Some(Tok::Star) => Node::Star(base),
            // `a.true`, `a.null`: names that lex as literals.
            Some(Tok::Bool(flag)) => Node::Prop(base, flag.to_string()),
            Some(Tok::Null) => Node::Prop(base, "null".into()),
            tok => return Err(format!("expected a property name, found {tok:?}")),
        })
    }

    /// What follows a `[`.
    fn index(&mut self, base: Node) -> Result<Node, String> {
        if self.peek() == Some(&Tok::Star) {
            self.at += 1;
            self.expect(&Tok::RBracket)?;
            return Ok(Node::Star(Box::new(base)));
        }
        let index = self.or()?;
        self.expect(&Tok::RBracket)?;
        Ok(Node::Index(Box::new(base), Box::new(index)))
    }

    fn primary(&mut self) -> Result<Node, String> {
        match self.next() {
            Some(Tok::Null) => Ok(Node::Lit(Value::Null)),
            Some(Tok::Bool(flag)) => Ok(Node::Lit(Value::Bool(flag))),
            Some(Tok::Num(num)) => Ok(Node::Lit(Loose::number(num))),
            Some(Tok::Str(text)) => Ok(Node::Lit(Value::String(text))),
            Some(Tok::LParen) => {
                let inner = self.or()?;
                self.expect(&Tok::RParen)?;
                Ok(inner)
            }
            Some(Tok::Ident(name)) => {
                if self.peek() == Some(&Tok::LParen) {
                    self.at += 1;
                    Ok(Node::Call(name.to_ascii_lowercase(), self.arguments()?))
                } else {
                    Ok(Node::Context(name.to_ascii_lowercase()))
                }
            }
            tok => Err(format!("unexpected {tok:?}")),
        }
    }

    /// A call's arguments and its `)`.
    fn arguments(&mut self) -> Result<Vec<Node>, String> {
        let mut args = Vec::new();
        if self.peek() == Some(&Tok::RParen) {
            self.at += 1;
            return Ok(args);
        }
        loop {
            args.push(self.or()?);
            match self.next() {
                Some(Tok::Comma) => {}
                Some(Tok::RParen) => return Ok(args),
                tok => return Err(format!("expected , or ), found {tok:?}")),
            }
        }
    }
}
