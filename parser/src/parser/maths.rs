use logos::Span;
use nary_tree::NodeRef;
use std::{
    fmt::Debug,
    num::{ParseFloatError, ParseIntError},
};
use thiserror::Error;

use crate::{
    cursor::{Cursor, CursorError, SliceCursor},
    lexer::TokenType,
    parser::ast::{Node, ParseTree},
};

#[derive(Debug, Error)]
pub enum MathsParseError {
    #[error(transparent)]
    LexError(#[from] CursorError),
    #[error("Could not parse f32")]
    F32Error(#[from]   ParseFloatError),
    #[error("Could not parse i32")]
    I32Error(#[from] ParseIntError),
    #[error("Expected {0}")]
    Expected(String),
}

type Result<T> = std::result::Result<T, MathsParseError>;

#[derive(Debug, PartialEq, PartialOrd, strum::EnumDiscriminants, Clone, Copy)]
pub enum MathNode {
    I32(i32),
    F32(f32),
    Plus,
    Minus,
    Mul,
    Div,
}

impl MathNode {
    const TOKENS: &[TokenType] = &[
        TokenType::LiteralDecimal,
        TokenType::LiteralInteger,
        TokenType::Plus,
        TokenType::Minus,
        TokenType::Multiply,
        TokenType::Divide,
    ];

    const OP_TOKENS: &[TokenType] = &[
        TokenType::Plus,
        TokenType::Minus,
        TokenType::Divide,
        TokenType::Multiply,
    ];
}

fn try_parse_float(
    cursor: &mut SliceCursor<(TokenType, Span)>,
    source: &str,
) -> Result<Option<Node<MathNode>>> {
    use TokenType::*;
    if cursor.peek_next()?.0 == LiteralDecimal {
        let (_, span) = cursor.next()?;
        let s = &source[span.clone()];
        Ok(Some(Node {
            data: MathNode::F32(s.parse::<f32>()?),
            span: span.clone(),
        }))
    } else {
        Ok(None)
    }
}

fn try_parse_int(
    cursor: &mut SliceCursor<(TokenType, Span)>,
    source: &str,
) -> Result<Option<Node<MathNode>>> {
    use TokenType::*;
    if cursor.peek_next()?.0 == LiteralInteger {
        let (_, span) = cursor.next()?;
        let s = &source[span.clone()];
        Ok(Some(Node {
            data: MathNode::I32(s.parse::<i32>()?),
            span: span.clone(),
        }))
    } else {
        Ok(None)
    }
}

fn try_parse_op(
    cursor: &mut SliceCursor<(TokenType, Span)>,
    _source: &str,
) -> Result<Option<Node<MathNode>>> {
    use TokenType::*;
    if MathNode::OP_TOKENS.contains(&cursor.peek_next()?.0) {
        let (op, span) = cursor.next()?;
        Ok(Some(Node {
            span: span.clone(),
            data: match op {
                Plus => MathNode::Plus,
                Minus => MathNode::Minus,
                Divide => MathNode::Div,
                Multiply => MathNode::Mul,
                _ => unreachable!(),
            },
        }))
    } else {
        Ok(None)
    }
}
pub fn parse_math_expr(
    cursor: &mut SliceCursor<(TokenType, Span)>,
    source: &str,
) -> Result<ParseTree<MathNode>> {
    let mut tree = ParseTree::<MathNode>::new();
    let mut lhs = tree.insert_orphaned(parse_operand(cursor, source)?);
    while let Ok(next) = cursor.peek_next()
        && MathNode::TOKENS.contains(&next.0)
    {
        let op = try_parse_op(cursor, source)?.ok_or(MathsParseError::Expected(format!(
            "one of: {:?}",
            MathNode::OP_TOKENS
        )))?;
        let rhs = parse_operand(cursor, source)?;

        let op_node = tree.set_root(op);
        tree.get_mut(op_node).unwrap().prepend_orphaned(lhs);
        tree.get_mut(op_node).unwrap().append(rhs);
        lhs = op_node;
    }
    Ok(tree)
}

fn parse_operand(
    cursor: &mut SliceCursor<'_, (TokenType, std::ops::Range<usize>)>,
    source: &str,
) -> Result<Node<MathNode>> {
    use TokenType::*;
    Ok(try_parse_float(cursor, source)?
        .or(try_parse_int(cursor, source)?)
        .ok_or(MathsParseError::Expected(format!(
            "{:?}",
            [LiteralDecimal, LiteralInteger]
        )))?)
}

fn show_op(node: MathNode) -> &'static str {
    match node {
        MathNode::Div => "/",
        MathNode::Mul => "*",
        MathNode::Plus => "+",
        MathNode::Minus => "-",
        _ => unreachable!(),
    }
}
fn pprint(node: NodeRef<Node<MathNode>>) -> String {
    let data = node.data();
    match data.data {
        MathNode::F32(float) => float.to_string(),
        MathNode::I32(int) => int.to_string(),
        op => format!(
            "({} {} {})",
            pprint(node.first_child().unwrap()),
            show_op(op),
            pprint(node.last_child().unwrap())
        ),
    }
}

#[cfg(test)]
mod tests {
    use std::fmt::Debug;

    use logos::Logos;

    use crate::{
        cursor::SliceCursor,
        lexer::TokenType,
        parser::maths::{parse_math_expr, pprint},
    };

    #[test]
    fn test_parse_expr() {
        let source = "1 + 3.2 / 7";
        let lexer = TokenType::lexer(source).spanned();
        let tokens = lexer
            .filter_map(|(r, span)| Some((r.ok()?, span)))
            .collect::<Vec<_>>();
        dbg!(&tokens);
        let mut cursor = SliceCursor::new(&tokens).unwrap();

        println!(
            "{}",
            pprint(
                parse_math_expr(&mut cursor, source)
                    .unwrap()
                    .root()
                    .unwrap()
            )
        );
    }
}
