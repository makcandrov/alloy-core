use crate::{
    Lit, LitDenominated, SolIdent, Spanned, SubDenomination, Type, kw, utils::ParseNested,
};
use proc_macro2::{Ident, Span};
use std::fmt;
use syn::{
    Result, Token,
    ext::IdentExt,
    parse::{Lookahead1, Parse, ParseStream},
    token::{Bracket, Paren},
};

mod array;
pub use array::{ExprArray, ExprIndex};

mod args;
pub use args::{
    ArgList, ArgListImpl, ExprCall, ExprCallOptions, ExprPayable, NamedArg, NamedArgList,
};

mod binary;
pub use binary::{BinOp, ExprBinary};

mod member;
pub use member::ExprMember;

mod ternary;
pub use ternary::ExprTernary;

mod tuple;
pub use tuple::ExprTuple;

mod r#type;
pub use r#type::{ExprNew, ExprTypeCall};

mod unary;
pub use unary::{ExprDelete, ExprPostfix, ExprUnary, PostUnOp, UnOp};

/// An expression.
///
/// Solidity reference:
/// <https://docs.soliditylang.org/en/latest/grammar.html#a4.SolidityParser.expression>
#[derive(Clone)]
pub enum Expr {
    /// An array literal expression: `[a, b, c, d]`.
    Array(ExprArray),

    /// A binary operation: `a + b`, `a += b`.
    Binary(ExprBinary),

    /// A function call expression: `foo(42)` or `foo({ bar: 42 })`.
    Call(ExprCall),

    /// Function call options: `foo.bar{ value: 1, gas: 2 }`.
    CallOptions(ExprCallOptions),

    /// A unary `delete` expression: `delete vector`.
    Delete(ExprDelete),

    /// An identifier: `foo`.
    Ident(SolIdent),

    /// A square bracketed indexing expression: `vector[2]`.
    Index(ExprIndex),

    /// A literal: `hex"1234"`.
    Lit(Lit),

    /// A number literal with a sub-denomination: `1 ether`.
    LitDenominated(LitDenominated),

    /// Access of a named member: `obj.k`.
    Member(ExprMember),

    /// A `new` expression: `new Contract`.
    New(ExprNew),

    /// A `payable` expression: `payable(address(0x...))`.
    Payable(ExprPayable),

    /// A postfix unary expression: `foo++`.
    Postfix(ExprPostfix),

    /// A ternary (AKA conditional) expression: `foo ? bar : baz`.
    Ternary(ExprTernary),

    /// A tuple expression: `(a, b, c, d)`.
    Tuple(ExprTuple),

    /// A type name.
    ///
    /// Cannot be `Custom`, as custom identifiers are parsed as `Ident` instead.
    Type(Type),

    /// A `type()` expression: `type(uint256)`
    TypeCall(ExprTypeCall),

    /// A unary operation: `!x`, `-x`.
    Unary(ExprUnary),
}

impl fmt::Debug for Expr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Expr::")?;
        match self {
            Self::Array(expr) => expr.fmt(f),
            Self::Binary(expr) => expr.fmt(f),
            Self::Call(expr) => expr.fmt(f),
            Self::CallOptions(expr) => expr.fmt(f),
            Self::Delete(expr) => expr.fmt(f),
            Self::Ident(ident) => ident.fmt(f),
            Self::Index(expr) => expr.fmt(f),
            Self::Lit(lit) => lit.fmt(f),
            Self::LitDenominated(lit) => lit.fmt(f),
            Self::Member(expr) => expr.fmt(f),
            Self::New(expr) => expr.fmt(f),
            Self::Payable(expr) => expr.fmt(f),
            Self::Postfix(expr) => expr.fmt(f),
            Self::Ternary(expr) => expr.fmt(f),
            Self::Tuple(expr) => expr.fmt(f),
            Self::Type(ty) => ty.fmt(f),
            Self::TypeCall(expr) => expr.fmt(f),
            Self::Unary(expr) => expr.fmt(f),
        }
    }
}

impl Parse for Expr {
    fn parse(input: ParseStream<'_>) -> Result<Self> {
        // skip any attributes
        let _ = input.call(syn::Attribute::parse_outer)?;

        debug!("  > Expr: {:?}", input.to_string());
        Self::parse_expression(input)
    }
}

impl Spanned for Expr {
    fn span(&self) -> Span {
        match self {
            Self::Array(expr) => expr.span(),
            Self::Binary(expr) => expr.span(),
            Self::Call(expr) => expr.span(),
            Self::CallOptions(expr) => expr.span(),
            Self::Delete(expr) => expr.span(),
            Self::Ident(ident) => ident.span(),
            Self::Index(expr) => expr.span(),
            Self::Lit(lit) => lit.span(),
            Self::LitDenominated(lit) => lit.span(),
            Self::Member(expr) => expr.span(),
            Self::New(expr) => expr.span(),
            Self::Payable(expr) => expr.span(),
            Self::Postfix(expr) => expr.span(),
            Self::Ternary(expr) => expr.span(),
            Self::Tuple(expr) => expr.span(),
            Self::Type(ty) => ty.span(),
            Self::TypeCall(expr) => expr.span(),
            Self::Unary(expr) => expr.span(),
        }
    }

    fn set_span(&mut self, span: Span) {
        match self {
            Self::Array(expr) => expr.set_span(span),
            Self::Binary(expr) => expr.set_span(span),
            Self::Call(expr) => expr.set_span(span),
            Self::CallOptions(expr) => expr.set_span(span),
            Self::Delete(expr) => expr.set_span(span),
            Self::Ident(ident) => ident.set_span(span),
            Self::Index(expr) => expr.set_span(span),
            Self::Lit(lit) => lit.set_span(span),
            Self::LitDenominated(lit) => lit.set_span(span),
            Self::Member(expr) => expr.set_span(span),
            Self::New(expr) => expr.set_span(span),
            Self::Payable(expr) => expr.set_span(span),
            Self::Postfix(expr) => expr.set_span(span),
            Self::Ternary(expr) => expr.set_span(span),
            Self::Tuple(expr) => expr.set_span(span),
            Self::Type(ty) => ty.set_span(span),
            Self::TypeCall(expr) => expr.set_span(span),
            Self::Unary(expr) => expr.set_span(span),
        }
    }
}

impl Expr {
    pub fn peel_parens(&self) -> &Self {
        let mut expr = self;
        while let Some(inner) = expr.peel_paren() {
            expr = inner;
        }
        expr
    }

    fn peel_paren(&self) -> Option<&Self> {
        if let Self::Tuple(t) = self {
            if t.elems.len() == 1 {
                return Some(&t.elems[0]);
            }
        }
        None
    }

    /// Parses an expression, including assignments and conditionals.
    fn parse_expression(input: ParseStream<'_>) -> Result<Self> {
        // `||` (level 13) is the loosest binary operator.
        let expression = Self::parse_binary_expression(input, 13)?;
        if BinOp::peek_op(input).is_some_and(BinOp::is_assignment_op) {
            ExprBinary::parse_nested(expression.into(), input).map(Self::Binary)
        } else if input.peek(Token![?]) {
            // Undocumented: as in solc, both branches are full expressions, so `a ? b : c = d` is
            // `a ? b : (c = d)`.
            // https://github.com/ethereum/solidity/blob/08ec22bd62087af25ac665653b117b2c3e19c9ab/libsolidity/parsing/Parser.cpp#L1841-L1850
            ExprTernary::parse_nested(expression.into(), input).map(Self::Ternary)
        } else {
            Ok(expression)
        }
    }

    /// Parses a unary expression followed by any binary operators with a precedence of at most
    /// `max_precedence`.
    ///
    /// Like solc's parser, this is named after a precedence level: the result is only an
    /// [`Expr::Binary`] if such an operator follows.
    fn parse_binary_expression(input: ParseStream<'_>, max_precedence: u8) -> Result<Self> {
        let mut expression = Self::parse_unary_expression(input)?;
        while BinOp::peek_op(input).is_some_and(|op| op.precedence() <= max_precedence) {
            expression = Self::Binary(ExprBinary::parse_nested(expression.into(), input)?);
            debug!(" << Expr: {expression:?}");
        }
        Ok(expression)
    }

    /// Parses a left-hand-side expression with any prefix operators or one postfix `++`/`--`.
    ///
    /// Like solc's parser, this is named after a precedence level: the result may be the
    /// left-hand-side expression alone.
    fn parse_unary_expression(input: ParseStream<'_>) -> Result<Self> {
        // "The unary `+` operator is now disallowed."
        // https://docs.soliditylang.org/en/latest/050-breaking-changes.html#syntax
        if input.peek(Token![+]) && !input.peek2(Token![+]) {
            return Err(input.error("Use of unary + is disallowed."));
        }
        let lookahead = input.lookahead1();
        if UnOp::peek(input, &lookahead) {
            input.parse().map(Self::Unary)
        } else if lookahead.peek(kw::delete) {
            input.parse().map(Self::Delete)
        } else {
            let sub_expression = Self::parse_left_hand_side_expression(input, lookahead)?;
            // Undocumented: as in solc, at most one postfix `++`/`--` is allowed and nothing may
            // follow it.
            // https://github.com/ethereum/solidity/blob/08ec22bd62087af25ac665653b117b2c3e19c9ab/libsolidity/parsing/Parser.cpp#L1902-L1913
            if PostUnOp::peek(input, &input.lookahead1()) {
                ExprPostfix::parse_nested(sub_expression.into(), input).map(Self::Postfix)
            } else {
                Ok(sub_expression)
            }
        }
    }

    /// Parses a primary, `new` or `payable` expression, followed by any accesses and calls.
    ///
    /// Solidity reference:
    /// <https://docs.soliditylang.org/en/latest/grammar.html#syntax-rule-SolidityParser.expression>
    fn parse_left_hand_side_expression(
        input: ParseStream<'_>,
        lookahead: Lookahead1<'_>,
    ) -> Result<Self> {
        let mut expression = if lookahead.peek(kw::new) {
            input.parse().map(Self::New)?
        } else if lookahead.peek(kw::payable) {
            input.parse().map(Self::Payable)?
        } else {
            Self::parse_primary_expression(input, lookahead)?
        };
        debug!("  < Expr: {expression:?}");
        loop {
            expression = if input.peek(Bracket) {
                ExprIndex::parse_nested(expression.into(), input).map(Self::Index)?
            } else if input.peek(Token![.]) {
                ExprMember::parse_nested(expression.into(), input).map(Self::Member)?
            } else if input.peek(Paren) {
                ExprCall::parse_nested(expression.into(), input).map(Self::Call)?
            } else if ExprCallOptions::peek(input) {
                ExprCallOptions::parse_nested(expression.into(), input).map(Self::CallOptions)?
            } else {
                return Ok(expression);
            };
            debug!(" << Expr: {expression:?}");
        }
    }

    /// Parses a tuple, inline array, literal, `type(...)`, identifier or elementary type name.
    ///
    /// Solidity reference:
    /// <https://docs.soliditylang.org/en/latest/grammar.html#syntax-rule-SolidityParser.expression>
    fn parse_primary_expression(input: ParseStream<'_>, lookahead: Lookahead1<'_>) -> Result<Self> {
        if lookahead.peek(Paren) {
            input.parse().map(Self::Tuple)
        } else if lookahead.peek(Bracket) {
            input.parse().map(Self::Array)
        } else if Lit::peek(&lookahead) {
            match (input.parse()?, input.call(SubDenomination::parse_opt)?) {
                (Lit::Number(number), Some(denom)) => {
                    Ok(Self::LitDenominated(LitDenominated { number, denom }))
                }
                (lit, None) => Ok(Self::Lit(lit)),
                (_, Some(denom)) => {
                    Err(syn::Error::new(denom.span(), "unexpected subdenomination for literal"))
                }
            }
        } else if lookahead.peek(Token![type]) {
            input.parse().map(Self::TypeCall)
        } else if lookahead.peek(Ident::peek_any) {
            let ident = input.call(Ident::parse_any)?;
            let ty = Type::parse_ident(ident.clone()).parse_payable(input);
            if ty.is_custom() { Ok(Self::Ident(ident.into())) } else { Ok(Self::Type(ty)) }
        } else {
            Err(lookahead.error())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{LitNumber, Stmt};

    /// Renders `expr` with every operation parenthesized.
    fn render(expr: &Expr) -> String {
        match expr {
            Expr::Binary(e) => format!("({} {} {})", render(&e.left), e.op, render(&e.right)),
            Expr::Unary(e) => format!("({}{})", e.op, render(&e.expr)),
            Expr::Delete(e) => format!("(delete {})", render(&e.expr)),
            Expr::Postfix(e) => format!("({}{})", render(&e.expr), e.op),
            Expr::Ternary(e) => {
                format!("({} ? {} : {})", render(&e.cond), render(&e.if_true), render(&e.if_false))
            }
            Expr::Member(e) => format!("({}.{})", render(&e.expr), render(&e.member)),
            Expr::Index(e) => format!("{}[{}]", render(&e.expr), render(e.start.as_ref().unwrap())),
            Expr::Call(e) => match &e.args.list {
                ArgListImpl::Unnamed(args) => {
                    let args = args.iter().map(render).collect::<Vec<_>>();
                    format!("{}({})", render(&e.expr), args.join(", "))
                }
                ArgListImpl::Named(_) => unimplemented!(),
            },
            Expr::CallOptions(e) => format!("{}{{..}}", render(&e.expr)),
            Expr::Tuple(e) if e.elems.len() == 1 => render(&e.elems[0]),
            Expr::Ident(ident) => ident.to_string(),
            Expr::Lit(Lit::Number(LitNumber::Int(n))) => n.base10_digits().to_string(),
            _ => unimplemented!("{expr:?}"),
        }
    }

    /// Asserts that `src` parses and renders as `expected`.
    #[track_caller]
    fn check(src: &str, expected: &str) {
        let expr: Expr = syn::parse_str(src).unwrap();
        assert_eq!(render(&expr), expected, "{src}");
    }

    /// Asserts that parsing `src` fails with the error message `expected`.
    #[track_caller]
    fn check_err(src: &str, expected: &str) {
        let err = syn::parse_str::<Expr>(src).unwrap_err();
        assert_eq!(err.to_string(), expected, "{src}");
    }

    #[test]
    fn binary_precedence() {
        check("1 + 2 + 3", "((1 + 2) + 3)");
        check("10 - 2 - 1", "((10 - 2) - 1)");
        check("2 * 2 + 1", "((2 * 2) + 1)");
        check("1 + 2 * 3", "(1 + (2 * 3))");
        check("2 ** 2 + 1", "((2 ** 2) + 1)");
        check("2 ** 3 ** 2", "(2 ** (3 ** 2))");
        check("a * b ** c", "(a * (b ** c))");
        check("(1 + 2) * 3", "((1 + 2) * 3)");
        check("1 << 2 + 3", "(1 << (2 + 3))");
        check("a & b == c", "((a & b) == c)");
        check("a | b ^ c & d", "(a | (b ^ (c & d)))");
        check("a < b == c < d", "((a < b) == (c < d))");
        check("a || b && c", "(a || (b && c))");
        check("a && b || c", "((a && b) || c)");
    }

    #[test]
    fn assignment_and_ternary() {
        check("a = b = c", "(a = (b = c))");
        check("a += b * c", "(a += (b * c))");
        check("a + b ? c : d + e", "((a + b) ? c : (d + e))");
        check("a ? b : c ? d : e", "(a ? b : (c ? d : e))");
        check("x = a ? b : c", "(x = (a ? b : c))");
        check("a ? b : c = d", "(a ? b : (c = d))");
    }

    #[test]
    fn unary_and_postfix_precedence() {
        check("-a + b", "((-a) + b)");
        check("-a ** 2", "((-a) ** 2)");
        check("!a && b", "((!a) && b)");
        check("~a[i] & b", "((~a[i]) & b)");
        check("i++ + 1", "((i++) + 1)");
        check("delete a[i]", "(delete a[i])");
        check("a.b + c", "((a.b) + c)");
        check("a.b.c", "((a.b).c)");
        check("a.b(c) * 2", "((a.b)(c) * 2)");
        check("f(x) * g(y) + h[1]", "((f(x) * g(y)) + h[1])");
        check("a.f{value: 1}(x) + 1", "((a.f){..}(x) + 1)");
    }

    #[test]
    fn rejected_like_solc() {
        check_err("+a", "Use of unary + is disallowed.");
        check_err("a + (+b)", "Use of unary + is disallowed.");
        check_err("a++.b", "unexpected token");
    }

    #[test]
    fn brace_after_expression_is_try_block() {
        let _: Stmt = syn::parse_str("try a.f() { x = 1; } catch {}").unwrap();
        let _: Stmt = syn::parse_str("try a.f{value: 1}() {} catch {}").unwrap();
        let _: Stmt = syn::parse_str("try a.f() returns (uint256 v) { x = v; } catch {}").unwrap();
    }
}
