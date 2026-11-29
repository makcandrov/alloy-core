use crate::{Expr, Spanned, utils::ParseNested};
use proc_macro2::Span;
use syn::{
    Result,
    parse::{Parse, ParseStream},
};

/// A binary operation: `a + b`, `a += b`.
#[derive(Clone, Debug)]
pub struct ExprBinary {
    pub left: Box<Expr>,
    pub op: BinOp,
    pub right: Box<Expr>,
}

impl ParseNested for ExprBinary {
    fn parse_nested(left: Box<Expr>, input: ParseStream<'_>) -> Result<Self> {
        let op: BinOp = input.parse()?;
        let right = if op.is_assignment_op() {
            // Assignment operators are right-associative:
            // https://docs.soliditylang.org/en/latest/grammar.html#syntax-rule-SolidityParser.expression
            Expr::parse_expression(input)?
        } else if op.is_pow() {
            // "Exponentiation is right associative, i.e., the expression `a**b**c` is parsed as
            // `a**(b**c)`."
            // https://docs.soliditylang.org/en/latest/080-breaking-changes.html#silent-changes-of-the-semantics
            Expr::parse_binary_expression(input, op.precedence())?
        } else {
            // Only tighter operators, so same-level operators group to the left.
            Expr::parse_binary_expression(input, op.precedence() - 1)?
        };
        Ok(Self { left, op, right: Box::new(right) })
    }
}

derive_parse!(ExprBinary);

impl Spanned for ExprBinary {
    fn span(&self) -> Span {
        let span = self.left.span();
        span.join(self.right.span()).unwrap_or(span)
    }

    fn set_span(&mut self, span: Span) {
        self.left.set_span(span);
        self.right.set_span(span);
    }
}

op_enum! {
    /// A binary operator: `+`, `+=`, `&`.
    pub enum BinOp {
        Le(<=),
        Ge(>=),
        Eq(==),
        Neq(!=),
        Or(||),
        And(&&),

        Assign(=),
        AddAssign(+=),
        SubAssign(-=),
        MulAssign(*=),
        DivAssign(/=),
        RemAssign(%=),
        BitAndAssign(&=),
        BitOrAssign(|=),
        BitXorAssign(^=),
        SarAssign(>>>=) peek3,
        ShlAssign(<<=),
        ShrAssign(>>=),

        Sar(>>>) peek3,
        Shr(>>),
        Shl(<<),
        BitAnd(&),
        BitOr(|),
        BitXor(^),

        Lt(<),
        Gt(>),

        Add(+),
        Sub(-),
        Pow(**) peek2,
        Mul(*),
        Div(/),
        Rem(%),
    }
}

impl BinOp {
    /// Returns the precedence of the operator. Lower values bind tighter.
    ///
    /// Solidity reference:
    /// <https://docs.soliditylang.org/en/latest/types.html#order-of-precedence-of-operators>
    pub const fn precedence(self) -> u8 {
        match self {
            Self::Pow(..) => 3,
            Self::Mul(..) | Self::Div(..) | Self::Rem(..) => 4,
            Self::Add(..) | Self::Sub(..) => 5,
            Self::Shl(..) | Self::Shr(..) | Self::Sar(..) => 6,
            Self::BitAnd(..) => 7,
            Self::BitXor(..) => 8,
            Self::BitOr(..) => 9,
            Self::Lt(..) | Self::Gt(..) | Self::Le(..) | Self::Ge(..) => 10,
            Self::Eq(..) | Self::Neq(..) => 11,
            Self::And(..) => 12,
            Self::Or(..) => 13,
            Self::Assign(..)
            | Self::AddAssign(..)
            | Self::SubAssign(..)
            | Self::MulAssign(..)
            | Self::DivAssign(..)
            | Self::RemAssign(..)
            | Self::BitAndAssign(..)
            | Self::BitOrAssign(..)
            | Self::BitXorAssign(..)
            | Self::SarAssign(..)
            | Self::ShlAssign(..)
            | Self::ShrAssign(..) => 14,
        }
    }

    /// Returns true if `self` is an assignment operator.
    #[inline]
    pub const fn is_assignment_op(self) -> bool {
        matches!(
            self,
            Self::Assign(..)
                | Self::AddAssign(..)
                | Self::SubAssign(..)
                | Self::MulAssign(..)
                | Self::DivAssign(..)
                | Self::RemAssign(..)
                | Self::BitAndAssign(..)
                | Self::BitOrAssign(..)
                | Self::BitXorAssign(..)
                | Self::SarAssign(..)
                | Self::ShlAssign(..)
                | Self::ShrAssign(..)
        )
    }
}
