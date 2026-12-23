use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct CellPos {
    pub col: usize,
    pub row: usize,
}

impl CellPos {
    pub fn new(col: usize, row: usize) -> Self {
        Self { col, row }
    }

    pub fn a1(&self) -> String {
        format!("{}{}", col_to_letters(self.col), self.row + 1)
    }

    #[allow(dead_code)]
    pub fn parse_a1(s: &str) -> Option<Self> {
        let s = s.trim();
        let bytes = s.as_bytes();
        let mut i = 0;
        if i < bytes.len() && bytes[i] == b'$' {
            i += 1;
        }
        let col_start = i;
        while i < bytes.len() && bytes[i].is_ascii_alphabetic() {
            i += 1;
        }
        if i == col_start {
            return None;
        }
        let col = letters_to_col(&s[col_start..i])?;
        if i < bytes.len() && bytes[i] == b'$' {
            i += 1;
        }
        let row_start = i;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
        if i == row_start || i != bytes.len() {
            return None;
        }
        let row_1: usize = s[row_start..i].parse().ok()?;
        if row_1 == 0 {
            return None;
        }
        Some(Self { col, row: row_1 - 1 })
    }
}

pub fn col_to_letters(mut col: usize) -> String {
    let mut out = String::new();
    loop {
        let rem = col % 26;
        out.push((b'A' + rem as u8) as char);
        if col < 26 {
            break;
        }
        col = col / 26 - 1;
    }
    out.chars().rev().collect()
}

pub fn letters_to_col(s: &str) -> Option<usize> {
    if s.is_empty() || s.len() > 3 {
        return None;
    }
    let mut acc: usize = 0;
    for b in s.bytes() {
        if !b.is_ascii_alphabetic() {
            return None;
        }
        let v = (b.to_ascii_uppercase() - b'A') as usize + 1;
        acc = acc.checked_mul(26)?.checked_add(v)?;
    }
    acc.checked_sub(1)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CalcError {
    Div0,
    Value,
    Ref,
    Name,
    Na,
    Num,
    Cycle,
    Error,
}

impl CalcError {
    pub fn as_str(&self) -> &'static str {
        match self {
            CalcError::Div0 => "#DIV/0!",
            CalcError::Value => "#VALUE!",
            CalcError::Ref => "#REF!",
            CalcError::Name => "#NAME?",
            CalcError::Na => "#N/A",
            CalcError::Num => "#NUM!",
            CalcError::Cycle => "#CYCLE!",
            CalcError::Error => "#ERROR!",
        }
    }

    pub fn from_literal(s: &str) -> Option<Self> {
        match s.to_ascii_uppercase().as_str() {
            "#DIV/0!" => Some(CalcError::Div0),
            "#VALUE!" => Some(CalcError::Value),
            "#REF!" => Some(CalcError::Ref),
            "#NAME?" => Some(CalcError::Name),
            "#N/A" => Some(CalcError::Na),
            "#NUM!" => Some(CalcError::Num),
            "#CYCLE!" => Some(CalcError::Cycle),
            "#ERROR!" => Some(CalcError::Error),
            _ => None,
        }
    }
}

impl fmt::Display for CalcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Value {
    Empty,
    Number(f64),
    Text(String),
    Bool(bool),
    Error(CalcError),
}

impl Value {
    pub fn is_empty(&self) -> bool {
        matches!(self, Value::Empty)
    }

    pub fn as_error(&self) -> Option<CalcError> {
        match self {
            Value::Error(e) => Some(*e),
            _ => None,
        }
    }

    pub fn to_number(&self) -> Result<f64, CalcError> {
        match self {
            Value::Empty => Ok(0.0),
            Value::Number(n) => {
                if n.is_finite() {
                    Ok(*n)
                } else {
                    Err(CalcError::Num)
                }
            }
            Value::Bool(b) => Ok(if *b { 1.0 } else { 0.0 }),
            Value::Text(s) => {
                if s.trim().is_empty() {
                    Ok(0.0)
                } else if let Some(n) = parse_numeric_text(s) {
                    Ok(n)
                } else {
                    Err(CalcError::Value)
                }
            }
            Value::Error(e) => Err(*e),
        }
    }

    pub fn to_bool(&self) -> Result<bool, CalcError> {
        match self {
            Value::Empty => Ok(false),
            Value::Bool(b) => Ok(*b),
            Value::Number(n) => Ok(*n != 0.0),
            Value::Text(s) => match s.trim().to_ascii_uppercase().as_str() {
                "TRUE" => Ok(true),
                "FALSE" => Ok(false),
                _ => Err(CalcError::Value),
            },
            Value::Error(e) => Err(*e),
        }
    }

    pub fn to_display_text(&self) -> String {
        match self {
            Value::Empty => String::new(),
            Value::Number(n) => format_plain_number(*n),
            Value::Text(s) => s.clone(),
            Value::Bool(b) => if *b { "TRUE".into() } else { "FALSE".into() },
            Value::Error(e) => e.as_str().into(),
        }
    }

    pub fn compare(&self, other: &Value) -> Result<std::cmp::Ordering, CalcError> {
        if let Value::Error(e) = self {
            return Err(*e);
        }
        if let Value::Error(e) = other {
            return Err(*e);
        }
        use std::cmp::Ordering;
        let ord = match (self, other) {
            (Value::Empty, Value::Empty) => Ordering::Equal,
            (Value::Empty, Value::Number(n)) => 0.0_f64.partial_cmp(n).unwrap_or(Ordering::Equal),
            (Value::Number(n), Value::Empty) => n.partial_cmp(&0.0).unwrap_or(Ordering::Equal),
            (Value::Empty, Value::Text(s)) => "".cmp(s.as_str()),
            (Value::Text(s), Value::Empty) => s.as_str().cmp(""),
            (Value::Empty, Value::Bool(b)) => false.cmp(b),
            (Value::Bool(b), Value::Empty) => b.cmp(&false),
            (Value::Number(a), Value::Number(b)) => a.partial_cmp(b).unwrap_or(Ordering::Equal),
            (Value::Text(a), Value::Text(b)) => a.to_lowercase().cmp(&b.to_lowercase()),
            (Value::Bool(a), Value::Bool(b)) => a.cmp(b),
            // Excel ordering: numbers < text < bools
            (Value::Number(_), Value::Text(_)) => Ordering::Less,
            (Value::Text(_), Value::Number(_)) => Ordering::Greater,
            (Value::Number(_), Value::Bool(_)) => Ordering::Less,
            (Value::Bool(_), Value::Number(_)) => Ordering::Greater,
            (Value::Text(_), Value::Bool(_)) => Ordering::Less,
            (Value::Bool(_), Value::Text(_)) => Ordering::Greater,
            _ => Ordering::Equal,
        };
        Ok(ord)
    }
}

pub fn format_plain_number(n: f64) -> String {
    if !n.is_finite() {
        return CalcError::Num.as_str().into();
    }
    let rounded = if n.abs() < 1e-12 { 0.0 } else { n };
    if (rounded - rounded.round()).abs() < 1e-9 && rounded.abs() < 1e15 {
        format!("{}", rounded.round() as i64)
    } else {
        let s = format!("{:.10}", rounded);
        let s = s.trim_end_matches('0').trim_end_matches('.');
        if s == "-0" { "0".into() } else { s.into() }
    }
}

pub fn parse_numeric_text(raw: &str) -> Option<f64> {
    let s = raw.trim();
    if s.is_empty() {
        return None;
    }
    // Strip currency symbols and commas
    let mut neg = false;
    let mut body = s;
    if body.starts_with('(') && body.ends_with(')') && body.len() > 2 {
        neg = true;
        body = &body[1..body.len() - 1];
    }
    let mut percent = false;
    if let Some(stripped) = body.strip_suffix('%') {
        percent = true;
        body = stripped.trim();
    }
    if let Some(stripped) = body.strip_prefix('-') {
        neg = !neg;
        body = stripped.trim();
    } else if let Some(stripped) = body.strip_prefix('+') {
        body = stripped.trim();
    }
    let body = body
        .trim_start_matches('$')
        .trim_start_matches('€')
        .trim_start_matches('£')
        .trim_start_matches('¥')
        .replace(',', "");
    if body.is_empty() {
        return None;
    }
    let mut n: f64 = body.parse().ok()?;
    if !n.is_finite() {
        return None;
    }
    if neg {
        n = -n;
    }
    if percent {
        n /= 100.0;
    }
    Some(n)
}

#[derive(Clone, Debug)]
struct CellRef {
    col: usize,
    row: usize,
    abs_col: bool,
    abs_row: bool,
}

#[derive(Clone, Debug)]
enum Expr {
    Number(f64),
    Text(String),
    Bool(bool),
    Error(CalcError),
    Cell(CellRef),
    Range(CellRef, CellRef),
    Unary { op: char, expr: Box<Expr> },
    PostfixPercent(Box<Expr>),
    Binary { op: BinOp, left: Box<Expr>, right: Box<Expr> },
    Call { name: String, args: Vec<Expr> },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Pow,
    Concat,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

#[derive(Clone, Debug, PartialEq)]
enum Token {
    Number(f64),
    Text(String),
    Ident(String),
    Error(CalcError),
    Plus,
    Minus,
    Star,
    Slash,
    Caret,
    Percent,
    Amp,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    LParen,
    RParen,
    Comma,
    Colon,
    Semicolon,
}

fn tokenize(input: &str) -> Result<Vec<Token>, CalcError> {
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;
    let mut tokens = Vec::new();
    while i < chars.len() {
        let ch = chars[i];
        if ch.is_whitespace() {
            i += 1;
            continue;
        }
        match ch {
            '+' => { tokens.push(Token::Plus); i += 1; }
            '-' => { tokens.push(Token::Minus); i += 1; }
            '*' => { tokens.push(Token::Star); i += 1; }
            '/' => { tokens.push(Token::Slash); i += 1; }
            '^' => { tokens.push(Token::Caret); i += 1; }
            '%' => { tokens.push(Token::Percent); i += 1; }
            '&' => { tokens.push(Token::Amp); i += 1; }
            '(' => { tokens.push(Token::LParen); i += 1; }
            ')' => { tokens.push(Token::RParen); i += 1; }
            ',' => { tokens.push(Token::Comma); i += 1; }
            ':' => { tokens.push(Token::Colon); i += 1; }
            ';' => { tokens.push(Token::Semicolon); i += 1; }
            '=' => { tokens.push(Token::Eq); i += 1; }
            '<' => {
                if i + 1 < chars.len() && chars[i + 1] == '=' {
                    tokens.push(Token::Le);
                    i += 2;
                } else if i + 1 < chars.len() && chars[i + 1] == '>' {
                    tokens.push(Token::Ne);
                    i += 2;
                } else {
                    tokens.push(Token::Lt);
                    i += 1;
                }
            }
            '>' => {
                if i + 1 < chars.len() && chars[i + 1] == '=' {
                    tokens.push(Token::Ge);
                    i += 2;
                } else {
                    tokens.push(Token::Gt);
                    i += 1;
                }
            }
            '!' => {
                if i + 1 < chars.len() && chars[i + 1] == '=' {
                    tokens.push(Token::Ne);
                    i += 2;
                } else {
                    return Err(CalcError::Error);
                }
            }
            '"' => {
                i += 1;
                let mut s = String::new();
                while i < chars.len() {
                    if chars[i] == '"' {
                        if i + 1 < chars.len() && chars[i + 1] == '"' {
                            s.push('"');
                            i += 2;
                        } else {
                            i += 1;
                            break;
                        }
                    } else {
                        s.push(chars[i]);
                        i += 1;
                    }
                }
                tokens.push(Token::Text(s));
            }
            '#' => {
                let start = i;
                i += 1;
                while i < chars.len()
                    && (chars[i].is_ascii_alphanumeric() || chars[i] == '/' || chars[i] == '!' || chars[i] == '?')
                {
                    let c = chars[i];
                    i += 1;
                    if c == '!' || c == '?' {
                        break;
                    }
                }
                let lit: String = chars[start..i].iter().collect();
                let err = CalcError::from_literal(&lit).unwrap_or(CalcError::Error);
                tokens.push(Token::Error(err));
            }
            '0'..='9' | '.' => {
                let start = i;
                while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                    i += 1;
                }
                if i < chars.len() && (chars[i] == 'e' || chars[i] == 'E') {
                    let save = i;
                    i += 1;
                    if i < chars.len() && (chars[i] == '+' || chars[i] == '-') {
                        i += 1;
                    }
                    let exp_digits = i;
                    while i < chars.len() && chars[i].is_ascii_digit() {
                        i += 1;
                    }
                    if i == exp_digits {
                        i = save;
                    }
                }
                let num_s: String = chars[start..i].iter().collect();
                let n: f64 = num_s.parse().map_err(|_| CalcError::Error)?;
                tokens.push(Token::Number(n));
            }
            c if c.is_ascii_alphabetic() || c == '$' || c == '_' => {
                let start = i;
                i += 1;
                while i < chars.len()
                    && (chars[i].is_ascii_alphanumeric() || chars[i] == '$' || chars[i] == '_' || chars[i] == '.')
                {
                    i += 1;
                }
                let ident: String = chars[start..i].iter().collect();
                tokens.push(Token::Ident(ident));
            }
            _ => return Err(CalcError::Error),
        }
    }
    Ok(tokens)
}

fn parse_cell_ref(s: &str) -> Option<CellRef> {
    let bytes = s.as_bytes();
    let mut i = 0;
    let abs_col = if i < bytes.len() && bytes[i] == b'$' {
        i += 1;
        true
    } else {
        false
    };
    let col_start = i;
    while i < bytes.len() && bytes[i].is_ascii_alphabetic() {
        i += 1;
    }
    if i == col_start {
        return None;
    }
    let col = letters_to_col(&s[col_start..i])?;
    let abs_row = if i < bytes.len() && bytes[i] == b'$' {
        i += 1;
        true
    } else {
        false
    };
    let row_start = i;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    if i == row_start || i != bytes.len() {
        return None;
    }
    let row_1: usize = s[row_start..i].parse().ok()?;
    if row_1 == 0 {
        return None;
    }
    Some(CellRef {
        col,
        row: row_1 - 1,
        abs_col,
        abs_row,
    })
}

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, pos: 0 }
    }

    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn next(&mut self) -> Option<Token> {
        let t = self.tokens.get(self.pos).cloned();
        if t.is_some() {
            self.pos += 1;
        }
        t
    }

    fn parse(&mut self) -> Result<Expr, CalcError> {
        if self.tokens.is_empty() {
            return Err(CalcError::Error);
        }
        let expr = self.parse_comparison()?;
        if self.pos < self.tokens.len() {
            return Err(CalcError::Error);
        }
        Ok(expr)
    }

    fn parse_comparison(&mut self) -> Result<Expr, CalcError> {
        let mut left = self.parse_concat()?;
        loop {
            let op = match self.peek() {
                Some(Token::Eq) => BinOp::Eq,
                Some(Token::Ne) => BinOp::Ne,
                Some(Token::Lt) => BinOp::Lt,
                Some(Token::Le) => BinOp::Le,
                Some(Token::Gt) => BinOp::Gt,
                Some(Token::Ge) => BinOp::Ge,
                _ => break,
            };
            self.next();
            let right = self.parse_concat()?;
            left = Expr::Binary { op, left: Box::new(left), right: Box::new(right) };
        }
        Ok(left)
    }

    fn parse_concat(&mut self) -> Result<Expr, CalcError> {
        let mut left = self.parse_add()?;
        while matches!(self.peek(), Some(Token::Amp)) {
            self.next();
            let right = self.parse_add()?;
            left = Expr::Binary { op: BinOp::Concat, left: Box::new(left), right: Box::new(right) };
        }
        Ok(left)
    }

    fn parse_add(&mut self) -> Result<Expr, CalcError> {
        let mut left = self.parse_mul()?;
        loop {
            let op = match self.peek() {
                Some(Token::Plus) => BinOp::Add,
                Some(Token::Minus) => BinOp::Sub,
                _ => break,
            };
            self.next();
            let right = self.parse_mul()?;
            left = Expr::Binary { op, left: Box::new(left), right: Box::new(right) };
        }
        Ok(left)
    }

    fn parse_mul(&mut self) -> Result<Expr, CalcError> {
        let mut left = self.parse_pow()?;
        loop {
            let op = match self.peek() {
                Some(Token::Star) => BinOp::Mul,
                Some(Token::Slash) => BinOp::Div,
                _ => break,
            };
            self.next();
            let right = self.parse_pow()?;
            left = Expr::Binary { op, left: Box::new(left), right: Box::new(right) };
        }
        Ok(left)
    }

    fn parse_pow(&mut self) -> Result<Expr, CalcError> {
        let left = self.parse_unary()?;
        if matches!(self.peek(), Some(Token::Caret)) {
            self.next();
            let right = self.parse_pow()?;
            return Ok(Expr::Binary { op: BinOp::Pow, left: Box::new(left), right: Box::new(right) });
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Expr, CalcError> {
        match self.peek() {
            Some(Token::Plus) => {
                self.next();
                Ok(Expr::Unary { op: '+', expr: Box::new(self.parse_unary()?) })
            }
            Some(Token::Minus) => {
                self.next();
                Ok(Expr::Unary { op: '-', expr: Box::new(self.parse_unary()?) })
            }
            _ => self.parse_postfix(),
        }
    }

    fn parse_postfix(&mut self) -> Result<Expr, CalcError> {
        let mut expr = self.parse_primary()?;
        while matches!(self.peek(), Some(Token::Percent)) {
            self.next();
            expr = Expr::PostfixPercent(Box::new(expr));
        }
        Ok(expr)
    }

    fn parse_primary(&mut self) -> Result<Expr, CalcError> {
        match self.next() {
            Some(Token::Number(n)) => Ok(Expr::Number(n)),
            Some(Token::Text(s)) => Ok(Expr::Text(s)),
            Some(Token::Error(e)) => Ok(Expr::Error(e)),
            Some(Token::LParen) => {
                let expr = self.parse_comparison()?;
                if !matches!(self.next(), Some(Token::RParen)) {
                    return Err(CalcError::Error);
                }
                Ok(expr)
            }
            Some(Token::Ident(name)) => {
                if matches!(self.peek(), Some(Token::LParen)) {
                    self.next();
                    let mut args = Vec::new();
                    if !matches!(self.peek(), Some(Token::RParen)) {
                        loop {
                            if matches!(self.peek(), Some(Token::Comma) | Some(Token::Semicolon)) {
                                args.push(Expr::Text(String::new()));
                            } else {
                                args.push(self.parse_comparison()?);
                            }
                            if matches!(self.peek(), Some(Token::Comma) | Some(Token::Semicolon)) {
                                self.next();
                            } else {
                                break;
                            }
                        }
                    }
                    if !matches!(self.next(), Some(Token::RParen)) {
                        return Err(CalcError::Error);
                    }
                    return Ok(Expr::Call { name: name.to_ascii_uppercase(), args });
                }
                let upper = name.to_ascii_uppercase();
                if upper == "TRUE" {
                    return Ok(Expr::Bool(true));
                }
                if upper == "FALSE" {
                    return Ok(Expr::Bool(false));
                }
                if let Some(start_ref) = parse_cell_ref(&name) {
                    if matches!(self.peek(), Some(Token::Colon)) {
                        self.next();
                        if let Some(Token::Ident(end_name)) = self.next() {
                            if let Some(end_ref) = parse_cell_ref(&end_name) {
                                return Ok(Expr::Range(start_ref, end_ref));
                            }
                        }
                        return Err(CalcError::Ref);
                    }
                    return Ok(Expr::Cell(start_ref));
                }
                Err(CalcError::Name)
            }
            _ => Err(CalcError::Error),
        }
    }
}

pub trait CellResolver {
    fn get_cell(&mut self, pos: CellPos) -> Value;
}

pub fn eval_formula(formula: &str, resolver: &mut dyn CellResolver) -> Value {
    let body = formula.strip_prefix('=').unwrap_or(formula).trim();
    if body.is_empty() {
        return Value::Empty;
    }
    let tokens = match tokenize(body) {
        Ok(t) => t,
        Err(e) => return Value::Error(e),
    };
    let expr = match Parser::new(tokens).parse() {
        Ok(e) => e,
        Err(e) => return Value::Error(e),
    };
    eval_expr(&expr, resolver)
}

pub fn extract_refs(formula: &str) -> Vec<(CellPos, CellPos)> {
    let Some(body) = formula.strip_prefix('=') else {
        return Vec::new();
    };
    let Ok(tokens) = tokenize(body) else {
        return Vec::new();
    };
    let Ok(expr) = Parser::new(tokens).parse() else {
        return Vec::new();
    };
    let mut out = Vec::new();
    collect_refs(&expr, &mut out);
    out
}

fn collect_refs(expr: &Expr, out: &mut Vec<(CellPos, CellPos)>) {
    match expr {
        Expr::Cell(r) => {
            let p = CellPos::new(r.col, r.row);
            out.push((p, p));
        }
        Expr::Range(a, b) => {
            out.push((
                CellPos::new(a.col.min(b.col), a.row.min(b.row)),
                CellPos::new(a.col.max(b.col), a.row.max(b.row)),
            ));
        }
        Expr::Unary { expr, .. } | Expr::PostfixPercent(expr) => collect_refs(expr, out),
        Expr::Binary { left, right, .. } => {
            collect_refs(left, out);
            collect_refs(right, out);
        }
        Expr::Call { args, .. } => {
            for a in args {
                collect_refs(a, out);
            }
        }
        _ => {}
    }
}

/// Shift relative cell references in a formula by `(dcol, drow)`.
pub fn shift_formula_refs(formula: &str, dcol: isize, drow: isize) -> String {
    let Some(body) = formula.strip_prefix('=') else {
        return formula.to_string();
    };
    let mut out = String::from("=");
    let chars: Vec<char> = body.chars().collect();
    let mut i = 0;
    let mut in_str = false;
    while i < chars.len() {
        let ch = chars[i];
        if ch == '"' {
            in_str = !in_str;
            out.push(ch);
            i += 1;
            continue;
        }
        if in_str {
            out.push(ch);
            i += 1;
            continue;
        }
        if ch.is_ascii_alphabetic() || ch == '$' {
            let start = i;
            let prev_is_ident = start > 0 && (chars[start - 1].is_ascii_alphanumeric() || chars[start - 1] == '_');
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '$' || chars[i] == '_' || chars[i] == '.') {
                i += 1;
            }
            let ident: String = chars[start..i].iter().collect();
            let next_is_paren = i < chars.len() && chars[i] == '(';
            if !prev_is_ident && !next_is_paren {
                if let Some(cr) = parse_cell_ref(&ident) {
                    let new_col = if cr.abs_col { cr.col as isize } else { cr.col as isize + dcol };
                    let new_row = if cr.abs_row { cr.row as isize } else { cr.row as isize + drow };
                    if new_col < 0 || new_row < 0 {
                        out.push_str("#REF!");
                    } else {
                        if cr.abs_col { out.push('$'); }
                        out.push_str(&col_to_letters(new_col as usize));
                        if cr.abs_row { out.push('$'); }
                        out.push_str(&(new_row as usize + 1).to_string());
                    }
                    continue;
                }
            }
            out.push_str(&ident);
            continue;
        }
        out.push(ch);
        i += 1;
    }
    out
}

fn eval_range_matrix(a: &CellRef, b: &CellRef, resolver: &mut dyn CellResolver) -> Vec<Vec<Value>> {
    let c0 = a.col.min(b.col);
    let c1 = a.col.max(b.col);
    let r0 = a.row.min(b.row);
    let r1 = a.row.max(b.row);
    let mut rows = Vec::with_capacity(r1 - r0 + 1);
    for r in r0..=r1 {
        let mut row = Vec::with_capacity(c1 - c0 + 1);
        for c in c0..=c1 {
            row.push(resolver.get_cell(CellPos::new(c, r)));
        }
        rows.push(row);
    }
    rows
}

fn flatten_arg_values(expr: &Expr, resolver: &mut dyn CellResolver, out: &mut Vec<Value>) {
    match expr {
        Expr::Range(a, b) => {
            let c0 = a.col.min(b.col);
            let c1 = a.col.max(b.col);
            let r0 = a.row.min(b.row);
            let r1 = a.row.max(b.row);
            for r in r0..=r1 {
                for c in c0..=c1 {
                    out.push(resolver.get_cell(CellPos::new(c, r)));
                }
            }
        }
        _ => out.push(eval_expr(expr, resolver)),
    }
}

fn collect_numbers(args: &[Expr], resolver: &mut dyn CellResolver) -> Result<Vec<f64>, CalcError> {
    let mut nums = Vec::new();
    for arg in args {
        match arg {
            Expr::Range(a, b) => {
                let c0 = a.col.min(b.col);
                let c1 = a.col.max(b.col);
                let r0 = a.row.min(b.row);
                let r1 = a.row.max(b.row);
                for r in r0..=r1 {
                    for c in c0..=c1 {
                        match resolver.get_cell(CellPos::new(c, r)) {
                            Value::Number(n) => nums.push(n),
                            Value::Error(e) => return Err(e),
                            _ => {}
                        }
                    }
                }
            }
            _ => match eval_expr(arg, resolver) {
                Value::Number(n) => nums.push(n),
                Value::Bool(b) => nums.push(if b { 1.0 } else { 0.0 }),
                Value::Text(s) => {
                    if let Some(n) = parse_numeric_text(&s) {
                        nums.push(n);
                    }
                }
                Value::Empty => {}
                Value::Error(e) => return Err(e),
            },
        }
    }
    Ok(nums)
}

fn eval_expr(expr: &Expr, resolver: &mut dyn CellResolver) -> Value {
    match expr {
        Expr::Number(n) => Value::Number(*n),
        Expr::Text(s) => Value::Text(s.clone()),
        Expr::Bool(b) => Value::Bool(*b),
        Expr::Error(e) => Value::Error(*e),
        Expr::Cell(r) => resolver.get_cell(CellPos::new(r.col, r.row)),
        Expr::Range(_, _) => Value::Error(CalcError::Value),
        Expr::Unary { op, expr } => {
            let v = eval_expr(expr, resolver);
            match v.to_number() {
                Ok(n) => Value::Number(if *op == '-' { -n } else { n }),
                Err(e) => Value::Error(e),
            }
        }
        Expr::PostfixPercent(expr) => {
            let v = eval_expr(expr, resolver);
            match v.to_number() {
                Ok(n) => Value::Number(n / 100.0),
                Err(e) => Value::Error(e),
            }
        }
        Expr::Binary { op, left, right } => {
            let lv = eval_expr(left, resolver);
            if let Value::Error(e) = lv {
                return Value::Error(e);
            }
            let rv = eval_expr(right, resolver);
            if let Value::Error(e) = rv {
                return Value::Error(e);
            }
            match op {
                BinOp::Concat => Value::Text(format!("{}{}", lv.to_display_text(), rv.to_display_text())),
                BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => {
                    match lv.compare(&rv) {
                        Ok(ord) => {
                            use std::cmp::Ordering;
                            let res = match op {
                                BinOp::Eq => ord == Ordering::Equal,
                                BinOp::Ne => ord != Ordering::Equal,
                                BinOp::Lt => ord == Ordering::Less,
                                BinOp::Le => ord != Ordering::Greater,
                                BinOp::Gt => ord == Ordering::Greater,
                                BinOp::Ge => ord != Ordering::Less,
                                _ => false,
                            };
                            Value::Bool(res)
                        }
                        Err(e) => Value::Error(e),
                    }
                }
                BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::Pow => {
                    let a = match lv.to_number() {
                        Ok(n) => n,
                        Err(e) => return Value::Error(e),
                    };
                    let b = match rv.to_number() {
                        Ok(n) => n,
                        Err(e) => return Value::Error(e),
                    };
                    let r = match op {
                        BinOp::Add => a + b,
                        BinOp::Sub => a - b,
                        BinOp::Mul => a * b,
                        BinOp::Div => {
                            if b == 0.0 {
                                return Value::Error(CalcError::Div0);
                            }
                            a / b
                        }
                        BinOp::Pow => a.powf(b),
                        _ => unreachable!(),
                    };
                    if r.is_finite() { Value::Number(r) } else { Value::Error(CalcError::Num) }
                }
            }
        }
        Expr::Call { name, args } => eval_function(name, args, resolver),
    }
}

fn matches_criteria(val: &Value, criteria: &Value) -> bool {
    let crit_s = match criteria {
        Value::Empty => return val.is_empty(),
        Value::Bool(b) => return val.to_bool().ok() == Some(*b),
        Value::Number(n) => return val.to_number().map(|v| (v - n).abs() < 1e-12).unwrap_or(false),
        Value::Text(s) => s.clone(),
        Value::Error(e) => return val.as_error() == Some(*e),
    };
    let ops = [">=", "<=", "<>", "!=", ">", "<", "="];
    for op in ops {
        if let Some(rest) = crit_s.strip_prefix(op) {
            let rhs = if let Some(n) = parse_numeric_text(rest) {
                Value::Number(n)
            } else {
                Value::Text(rest.to_string())
            };
            if let Ok(ord) = val.compare(&rhs) {
                use std::cmp::Ordering;
                return match op {
                    ">=" => ord != Ordering::Less,
                    "<=" => ord != Ordering::Greater,
                    "<>" | "!=" => ord != Ordering::Equal,
                    ">" => ord == Ordering::Greater,
                    "<" => ord == Ordering::Less,
                    "=" => ord == Ordering::Equal,
                    _ => false,
                };
            }
            return false;
        }
    }
    if let Some(n) = parse_numeric_text(&crit_s) {
        return val.to_number().map(|v| (v - n).abs() < 1e-12).unwrap_or(false);
    }
    wildcard_eq(&val.to_display_text().to_lowercase(), &crit_s.to_lowercase())
}

fn wildcard_eq(text: &str, pat: &str) -> bool {
    if !pat.contains('*') && !pat.contains('?') {
        return text == pat;
    }
    let t: Vec<char> = text.chars().collect();
    let p: Vec<char> = pat.chars().collect();
    let mut dp = vec![vec![false; p.len() + 1]; t.len() + 1];
    dp[0][0] = true;
    for j in 1..=p.len() {
        if p[j - 1] == '*' {
            dp[0][j] = dp[0][j - 1];
        }
    }
    for i in 1..=t.len() {
        for j in 1..=p.len() {
            dp[i][j] = match p[j - 1] {
                '*' => dp[i][j - 1] || dp[i - 1][j],
                '?' => dp[i - 1][j - 1],
                c => dp[i - 1][j - 1] && t[i - 1] == c,
            };
        }
    }
    dp[t.len()][p.len()]
}

fn require_num(args: &[Expr], idx: usize, resolver: &mut dyn CellResolver) -> Result<f64, CalcError> {
    let expr = args.get(idx).ok_or(CalcError::Value)?;
    eval_expr(expr, resolver).to_number()
}

fn require_text(args: &[Expr], idx: usize, resolver: &mut dyn CellResolver) -> Result<String, CalcError> {
    let expr = args.get(idx).ok_or(CalcError::Value)?;
    let v = eval_expr(expr, resolver);
    if let Value::Error(e) = v {
        return Err(e);
    }
    Ok(v.to_display_text())
}

fn eval_function(name: &str, args: &[Expr], resolver: &mut dyn CellResolver) -> Value {
    let num_res = |r: Result<f64, CalcError>| match r {
        Ok(n) if n.is_finite() => Value::Number(n),
        Ok(_) => Value::Error(CalcError::Num),
        Err(e) => Value::Error(e),
    };

    match name {
        // --- Math & Aggregation ---
        "SUM" => num_res(collect_numbers(args, resolver).map(|ns| ns.into_iter().sum())),
        "SUMSQ" => num_res(collect_numbers(args, resolver).map(|ns| ns.into_iter().map(|x| x * x).sum())),
        "AVERAGE" | "AVG" => num_res(collect_numbers(args, resolver).and_then(|ns| {
            if ns.is_empty() { Err(CalcError::Div0) } else { Ok(ns.iter().sum::<f64>() / ns.len() as f64) }
        })),
        "MIN" => num_res(collect_numbers(args, resolver).map(|ns| {
            ns.into_iter().fold(f64::INFINITY, f64::min)
        }).map(|v| if v.is_infinite() { 0.0 } else { v })),
        "MAX" => num_res(collect_numbers(args, resolver).map(|ns| {
            ns.into_iter().fold(f64::NEG_INFINITY, f64::max)
        }).map(|v| if v.is_infinite() { 0.0 } else { v })),
        "PRODUCT" => num_res(collect_numbers(args, resolver).map(|ns| {
            if ns.is_empty() { 0.0 } else { ns.into_iter().product() }
        })),
        "COUNT" => num_res(collect_numbers(args, resolver).map(|ns| ns.len() as f64)),
        "COUNTA" => {
            let mut vals = Vec::new();
            for a in args {
                flatten_arg_values(a, resolver, &mut vals);
            }
            Value::Number(vals.iter().filter(|v| !v.is_empty() && !matches!(v, Value::Text(s) if s.is_empty())).count() as f64)
        }
        "COUNTBLANK" => {
            let mut vals = Vec::new();
            for a in args {
                flatten_arg_values(a, resolver, &mut vals);
            }
            Value::Number(vals.iter().filter(|v| v.is_empty() || matches!(v, Value::Text(s) if s.is_empty())).count() as f64)
        }
        "MEDIAN" => num_res(collect_numbers(args, resolver).and_then(|mut ns| {
            if ns.is_empty() { return Err(CalcError::Num); }
            ns.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
            let mid = ns.len() / 2;
            Ok(if ns.len() % 2 == 1 { ns[mid] } else { (ns[mid - 1] + ns[mid]) / 2.0 })
        })),
        "STDEV" | "STDEV.S" => num_res(collect_numbers(args, resolver).and_then(|ns| {
            if ns.len() < 2 { return Err(CalcError::Div0); }
            let mean = ns.iter().sum::<f64>() / ns.len() as f64;
            let var = ns.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (ns.len() - 1) as f64;
            Ok(var.sqrt())
        })),
        "STDEV.P" | "STDEVP" => num_res(collect_numbers(args, resolver).and_then(|ns| {
            if ns.is_empty() { return Err(CalcError::Div0); }
            let mean = ns.iter().sum::<f64>() / ns.len() as f64;
            let var = ns.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / ns.len() as f64;
            Ok(var.sqrt())
        })),
        "VAR" | "VAR.S" => num_res(collect_numbers(args, resolver).and_then(|ns| {
            if ns.len() < 2 { return Err(CalcError::Div0); }
            let mean = ns.iter().sum::<f64>() / ns.len() as f64;
            Ok(ns.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (ns.len() - 1) as f64)
        })),
        "SUMPRODUCT" => {
            if args.is_empty() { return Value::Error(CalcError::Value); }
            let mut vecs: Vec<Vec<Value>> = Vec::new();
            for a in args {
                let mut v = Vec::new();
                flatten_arg_values(a, resolver, &mut v);
                vecs.push(v);
            }
            let len = vecs[0].len();
            if vecs.iter().any(|v| v.len() != len) {
                return Value::Error(CalcError::Value);
            }
            let mut total = 0.0;
            for i in 0..len {
                let mut prod = 1.0;
                for v in &vecs {
                    match &v[i] {
                        Value::Number(n) => prod *= *n,
                        Value::Bool(b) => prod *= if *b { 1.0 } else { 0.0 },
                        Value::Error(e) => return Value::Error(*e),
                        _ => prod *= 0.0,
                    }
                }
                total += prod;
            }
            Value::Number(total)
        }
        "ABS" => num_res(require_num(args, 0, resolver).map(f64::abs)),
        "SIGN" => num_res(require_num(args, 0, resolver).map(|n| if n > 0.0 { 1.0 } else if n < 0.0 { -1.0 } else { 0.0 })),
        "SQRT" => num_res(require_num(args, 0, resolver).and_then(|n| if n < 0.0 { Err(CalcError::Num) } else { Ok(n.sqrt()) })),
        "POWER" => num_res((|| Ok(require_num(args, 0, resolver)?.powf(require_num(args, 1, resolver)?)))()),
        "MOD" => num_res((|| {
            let a = require_num(args, 0, resolver)?;
            let b = require_num(args, 1, resolver)?;
            if b == 0.0 { return Err(CalcError::Div0); }
            Ok(a - b * (a / b).floor())
        })()),
        "INT" => num_res(require_num(args, 0, resolver).map(f64::floor)),
        "TRUNC" => num_res((|| {
            let n = require_num(args, 0, resolver)?;
            let d = if args.len() > 1 { require_num(args, 1, resolver)? as i32 } else { 0 };
            let factor = 10_f64.powi(d);
            Ok((n * factor).trunc() / factor)
        })()),
        "ROUND" => num_res((|| {
            let n = require_num(args, 0, resolver)?;
            let d = if args.len() > 1 { require_num(args, 1, resolver)? as i32 } else { 0 };
            let factor = 10_f64.powi(d);
            Ok((n * factor).round() / factor)
        })()),
        "ROUNDUP" => num_res((|| {
            let n = require_num(args, 0, resolver)?;
            let d = if args.len() > 1 { require_num(args, 1, resolver)? as i32 } else { 0 };
            let factor = 10_f64.powi(d);
            let r = if n >= 0.0 { (n * factor).ceil() } else { (n * factor).floor() };
            Ok(r / factor)
        })()),
        "ROUNDDOWN" => num_res((|| {
            let n = require_num(args, 0, resolver)?;
            let d = if args.len() > 1 { require_num(args, 1, resolver)? as i32 } else { 0 };
            let factor = 10_f64.powi(d);
            Ok((n * factor).trunc() / factor)
        })()),
        "FLOOR" => num_res((|| {
            let n = require_num(args, 0, resolver)?;
            let s = if args.len() > 1 { require_num(args, 1, resolver)? } else { 1.0 };
            if s == 0.0 { return Err(CalcError::Div0); }
            Ok((n / s).floor() * s)
        })()),
        "CEILING" => num_res((|| {
            let n = require_num(args, 0, resolver)?;
            let s = if args.len() > 1 { require_num(args, 1, resolver)? } else { 1.0 };
            if s == 0.0 { return Err(CalcError::Div0); }
            Ok((n / s).ceil() * s)
        })()),
        "PI" => Value::Number(std::f64::consts::PI),
        "SIN" => num_res(require_num(args, 0, resolver).map(f64::sin)),
        "COS" => num_res(require_num(args, 0, resolver).map(f64::cos)),
        "TAN" => num_res(require_num(args, 0, resolver).map(f64::tan)),
        "EXP" => num_res(require_num(args, 0, resolver).map(f64::exp)),
        "LN" => num_res(require_num(args, 0, resolver).and_then(|n| if n <= 0.0 { Err(CalcError::Num) } else { Ok(n.ln()) })),
        "LOG10" => num_res(require_num(args, 0, resolver).and_then(|n| if n <= 0.0 { Err(CalcError::Num) } else { Ok(n.log10()) })),
        "LOG" => num_res((|| {
            let n = require_num(args, 0, resolver)?;
            let base = if args.len() > 1 { require_num(args, 1, resolver)? } else { 10.0 };
            if n <= 0.0 || base <= 0.0 || base == 1.0 { return Err(CalcError::Num); }
            Ok(n.log(base))
        })()),
        "LARGE" => num_res((|| {
            let mut vals = Vec::new();
            flatten_arg_values(args.first().ok_or(CalcError::Value)?, resolver, &mut vals);
            let mut nums: Vec<f64> = vals.into_iter().filter_map(|v| match v { Value::Number(n) => Some(n), _ => None }).collect();
            let k = require_num(args, 1, resolver)? as usize;
            if k == 0 || k > nums.len() { return Err(CalcError::Num); }
            nums.sort_by(|a, b| b.partial_cmp(a).unwrap_or(std::cmp::Ordering::Equal));
            Ok(nums[k - 1])
        })()),
        "SMALL" => num_res((|| {
            let mut vals = Vec::new();
            flatten_arg_values(args.first().ok_or(CalcError::Value)?, resolver, &mut vals);
            let mut nums: Vec<f64> = vals.into_iter().filter_map(|v| match v { Value::Number(n) => Some(n), _ => None }).collect();
            let k = require_num(args, 1, resolver)? as usize;
            if k == 0 || k > nums.len() { return Err(CalcError::Num); }
            nums.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
            Ok(nums[k - 1])
        })()),

        // --- Conditional Stats ---
        "COUNTIF" => {
            if args.len() < 2 { return Value::Error(CalcError::Value); }
            let mut vals = Vec::new();
            flatten_arg_values(&args[0], resolver, &mut vals);
            let crit = eval_expr(&args[1], resolver);
            Value::Number(vals.iter().filter(|v| matches_criteria(v, &crit)).count() as f64)
        }
        "SUMIF" => {
            if args.len() < 2 { return Value::Error(CalcError::Value); }
            let mut range = Vec::new();
            flatten_arg_values(&args[0], resolver, &mut range);
            let crit = eval_expr(&args[1], resolver);
            let sum_range = if args.len() >= 3 {
                let mut sr = Vec::new();
                flatten_arg_values(&args[2], resolver, &mut sr);
                sr
            } else {
                range.clone()
            };
            let mut total = 0.0;
            for (i, v) in range.iter().enumerate() {
                if matches_criteria(v, &crit) {
                    if let Some(Value::Number(n)) = sum_range.get(i) {
                        total += *n;
                    }
                }
            }
            Value::Number(total)
        }
        "AVERAGEIF" => {
            if args.len() < 2 { return Value::Error(CalcError::Value); }
            let mut range = Vec::new();
            flatten_arg_values(&args[0], resolver, &mut range);
            let crit = eval_expr(&args[1], resolver);
            let avg_range = if args.len() >= 3 {
                let mut sr = Vec::new();
                flatten_arg_values(&args[2], resolver, &mut sr);
                sr
            } else {
                range.clone()
            };
            let mut total = 0.0;
            let mut count = 0usize;
            for (i, v) in range.iter().enumerate() {
                if matches_criteria(v, &crit) {
                    if let Some(Value::Number(n)) = avg_range.get(i) {
                        total += *n;
                        count += 1;
                    }
                }
            }
            if count == 0 { Value::Error(CalcError::Div0) } else { Value::Number(total / count as f64) }
        }
        "COUNTIFS" => {
            if args.len() < 2 || args.len() % 2 != 0 { return Value::Error(CalcError::Value); }
            let mut pairs = Vec::new();
            for chunk in args.chunks(2) {
                let mut vals = Vec::new();
                flatten_arg_values(&chunk[0], resolver, &mut vals);
                let crit = eval_expr(&chunk[1], resolver);
                pairs.push((vals, crit));
            }
            let len = pairs[0].0.len();
            let mut count = 0usize;
            for i in 0..len {
                if pairs.iter().all(|(vs, c)| vs.get(i).map(|v| matches_criteria(v, c)).unwrap_or(false)) {
                    count += 1;
                }
            }
            Value::Number(count as f64)
        }
        "SUMIFS" => {
            if args.len() < 3 || args.len() % 2 == 0 { return Value::Error(CalcError::Value); }
            let mut sum_range = Vec::new();
            flatten_arg_values(&args[0], resolver, &mut sum_range);
            let mut pairs = Vec::new();
            for chunk in args[1..].chunks(2) {
                let mut vals = Vec::new();
                flatten_arg_values(&chunk[0], resolver, &mut vals);
                let crit = eval_expr(&chunk[1], resolver);
                pairs.push((vals, crit));
            }
            let mut total = 0.0;
            for i in 0..sum_range.len() {
                if pairs.iter().all(|(vs, c)| vs.get(i).map(|v| matches_criteria(v, c)).unwrap_or(false)) {
                    if let Some(Value::Number(n)) = sum_range.get(i) {
                        total += *n;
                    }
                }
            }
            Value::Number(total)
        }

        // --- Logic ---
        "TRUE" => Value::Bool(true),
        "FALSE" => Value::Bool(false),
        "IF" => {
            if args.len() < 2 { return Value::Error(CalcError::Value); }
            let cond = eval_expr(&args[0], resolver);
            match cond.to_bool() {
                Ok(true) => eval_expr(&args[1], resolver),
                Ok(false) => args.get(2).map(|e| eval_expr(e, resolver)).unwrap_or(Value::Bool(false)),
                Err(e) => Value::Error(e),
            }
        }
        "IFS" => {
            if args.len() < 2 || args.len() % 2 != 0 { return Value::Error(CalcError::Value); }
            for chunk in args.chunks(2) {
                match eval_expr(&chunk[0], resolver).to_bool() {
                    Ok(true) => return eval_expr(&chunk[1], resolver),
                    Ok(false) => {}
                    Err(e) => return Value::Error(e),
                }
            }
            Value::Error(CalcError::Na)
        }
        "SWITCH" => {
            if args.len() < 3 { return Value::Error(CalcError::Value); }
            let target = eval_expr(&args[0], resolver);
            let mut i = 1;
            while i + 1 < args.len() {
                let candidate = eval_expr(&args[i], resolver);
                if target.compare(&candidate).ok() == Some(std::cmp::Ordering::Equal) {
                    return eval_expr(&args[i + 1], resolver);
                }
                i += 2;
            }
            if i < args.len() { eval_expr(&args[i], resolver) } else { Value::Error(CalcError::Na) }
        }
        "AND" => {
            let mut vals = Vec::new();
            for a in args { flatten_arg_values(a, resolver, &mut vals); }
            let mut any = false;
            for v in vals {
                if v.is_empty() { continue; }
                any = true;
                match v.to_bool() {
                    Ok(false) => return Value::Bool(false),
                    Ok(true) => {}
                    Err(e) => return Value::Error(e),
                }
            }
            if any { Value::Bool(true) } else { Value::Error(CalcError::Value) }
        }
        "OR" => {
            let mut vals = Vec::new();
            for a in args { flatten_arg_values(a, resolver, &mut vals); }
            let mut any = false;
            for v in vals {
                if v.is_empty() { continue; }
                any = true;
                match v.to_bool() {
                    Ok(true) => return Value::Bool(true),
                    Ok(false) => {}
                    Err(e) => return Value::Error(e),
                }
            }
            if any { Value::Bool(false) } else { Value::Error(CalcError::Value) }
        }
        "NOT" => match args.first().map(|a| eval_expr(a, resolver).to_bool()) {
            Some(Ok(b)) => Value::Bool(!b),
            Some(Err(e)) => Value::Error(e),
            None => Value::Error(CalcError::Value),
        },
        "XOR" => {
            let mut vals = Vec::new();
            for a in args { flatten_arg_values(a, resolver, &mut vals); }
            let mut trues = 0usize;
            for v in vals {
                if v.is_empty() { continue; }
                match v.to_bool() {
                    Ok(true) => trues += 1,
                    Ok(false) => {}
                    Err(e) => return Value::Error(e),
                }
            }
            Value::Bool(trues % 2 == 1)
        }
        "IFERROR" => {
            if args.len() < 2 { return Value::Error(CalcError::Value); }
            let v = eval_expr(&args[0], resolver);
            if matches!(v, Value::Error(_)) { eval_expr(&args[1], resolver) } else { v }
        }
        "IFNA" => {
            if args.len() < 2 { return Value::Error(CalcError::Value); }
            let v = eval_expr(&args[0], resolver);
            if matches!(v, Value::Error(CalcError::Na)) { eval_expr(&args[1], resolver) } else { v }
        }

        // --- Lookup & Reference ---
        "VLOOKUP" => {
            if args.len() < 3 { return Value::Error(CalcError::Value); }
            let key = eval_expr(&args[0], resolver);
            let Expr::Range(a, b) = &args[1] else { return Value::Error(CalcError::Value); };
            let col_idx = match require_num(args, 2, resolver) {
                Ok(n) if n >= 1.0 => n as usize - 1,
                _ => return Value::Error(CalcError::Value),
            };
            let approx = args.get(3).map(|e| eval_expr(e, resolver).to_bool().unwrap_or(true)).unwrap_or(true);
            let mat = eval_range_matrix(a, b, resolver);
            if mat.is_empty() || col_idx >= mat[0].len() {
                return Value::Error(CalcError::Ref);
            }
            if approx {
                let mut best: Option<usize> = None;
                for (i, row) in mat.iter().enumerate() {
                    if let Ok(ord) = row[0].compare(&key) {
                        if ord != std::cmp::Ordering::Greater {
                            best = Some(i);
                        }
                    }
                }
                best.map(|i| mat[i][col_idx].clone()).unwrap_or(Value::Error(CalcError::Na))
            } else {
                for row in &mat {
                    if row[0].compare(&key).ok() == Some(std::cmp::Ordering::Equal) {
                        return row[col_idx].clone();
                    }
                }
                Value::Error(CalcError::Na)
            }
        }
        "HLOOKUP" => {
            if args.len() < 3 { return Value::Error(CalcError::Value); }
            let key = eval_expr(&args[0], resolver);
            let Expr::Range(a, b) = &args[1] else { return Value::Error(CalcError::Value); };
            let row_idx = match require_num(args, 2, resolver) {
                Ok(n) if n >= 1.0 => n as usize - 1,
                _ => return Value::Error(CalcError::Value),
            };
            let mat = eval_range_matrix(a, b, resolver);
            if row_idx >= mat.len() { return Value::Error(CalcError::Ref); }
            for (c, cell) in mat[0].iter().enumerate() {
                if cell.compare(&key).ok() == Some(std::cmp::Ordering::Equal) {
                    return mat[row_idx][c].clone();
                }
            }
            Value::Error(CalcError::Na)
        }
        "XLOOKUP" => {
            if args.len() < 3 { return Value::Error(CalcError::Value); }
            let key = eval_expr(&args[0], resolver);
            let mut lookup = Vec::new();
            flatten_arg_values(&args[1], resolver, &mut lookup);
            let mut ret = Vec::new();
            flatten_arg_values(&args[2], resolver, &mut ret);
            for (i, v) in lookup.iter().enumerate() {
                if v.compare(&key).ok() == Some(std::cmp::Ordering::Equal) {
                    return ret.get(i).cloned().unwrap_or(Value::Error(CalcError::Ref));
                }
            }
            args.get(3).map(|e| eval_expr(e, resolver)).unwrap_or(Value::Error(CalcError::Na))
        }
        "INDEX" => {
            if args.len() < 2 { return Value::Error(CalcError::Value); }
            let Expr::Range(a, b) = &args[0] else { return Value::Error(CalcError::Value); };
            let mat = eval_range_matrix(a, b, resolver);
            let r = match require_num(args, 1, resolver) {
                Ok(n) if n >= 1.0 => n as usize - 1,
                _ => return Value::Error(CalcError::Value),
            };
            let c = if args.len() >= 3 {
                match require_num(args, 2, resolver) {
                    Ok(n) if n >= 1.0 => n as usize - 1,
                    _ => return Value::Error(CalcError::Value),
                }
            } else {
                0
            };
            mat.get(r).and_then(|row| row.get(c)).cloned().unwrap_or(Value::Error(CalcError::Ref))
        }
        "MATCH" => {
            if args.len() < 2 { return Value::Error(CalcError::Value); }
            let key = eval_expr(&args[0], resolver);
            let mut vals = Vec::new();
            flatten_arg_values(&args[1], resolver, &mut vals);
            let match_type = args.get(2).and_then(|e| eval_expr(e, resolver).to_number().ok()).unwrap_or(1.0) as i32;
            if match_type == 0 {
                for (i, v) in vals.iter().enumerate() {
                    if matches_criteria(v, &key) {
                        return Value::Number((i + 1) as f64);
                    }
                }
                return Value::Error(CalcError::Na);
            }
            for (i, v) in vals.iter().enumerate() {
                if v.compare(&key).ok() == Some(std::cmp::Ordering::Equal) {
                    return Value::Number((i + 1) as f64);
                }
            }
            Value::Error(CalcError::Na)
        }
        "ROWS" => match args.first() {
            Some(Expr::Range(a, b)) => Value::Number((a.row.max(b.row) - a.row.min(b.row) + 1) as f64),
            Some(Expr::Cell(_)) => Value::Number(1.0),
            _ => Value::Error(CalcError::Value),
        },
        "COLUMNS" => match args.first() {
            Some(Expr::Range(a, b)) => Value::Number((a.col.max(b.col) - a.col.min(b.col) + 1) as f64),
            Some(Expr::Cell(_)) => Value::Number(1.0),
            _ => Value::Error(CalcError::Value),
        },
        "CHOOSE" => {
            let idx = match require_num(args, 0, resolver) {
                Ok(n) if n >= 1.0 => n as usize,
                _ => return Value::Error(CalcError::Value),
            };
            args.get(idx).map(|e| eval_expr(e, resolver)).unwrap_or(Value::Error(CalcError::Value))
        }

        // --- Text ---
        "CONCAT" | "CONCATENATE" => {
            let mut vals = Vec::new();
            for a in args { flatten_arg_values(a, resolver, &mut vals); }
            let mut s = String::new();
            for v in vals {
                if let Value::Error(e) = v { return Value::Error(e); }
                s.push_str(&v.to_display_text());
            }
            Value::Text(s)
        }
        "TEXTJOIN" => {
            if args.len() < 3 { return Value::Error(CalcError::Value); }
            let delim = match require_text(args, 0, resolver) { Ok(s) => s, Err(e) => return Value::Error(e) };
            let ignore_empty = eval_expr(&args[1], resolver).to_bool().unwrap_or(true);
            let mut vals = Vec::new();
            for a in &args[2..] { flatten_arg_values(a, resolver, &mut vals); }
            let parts: Vec<String> = vals
                .into_iter()
                .map(|v| v.to_display_text())
                .filter(|s| !ignore_empty || !s.is_empty())
                .collect();
            Value::Text(parts.join(&delim))
        }
        "LEFT" => {
            let s = match require_text(args, 0, resolver) { Ok(s) => s, Err(e) => return Value::Error(e) };
            let n = args.get(1).and_then(|e| eval_expr(e, resolver).to_number().ok()).unwrap_or(1.0).max(0.0) as usize;
            Value::Text(s.chars().take(n).collect())
        }
        "RIGHT" => {
            let s = match require_text(args, 0, resolver) { Ok(s) => s, Err(e) => return Value::Error(e) };
            let n = args.get(1).and_then(|e| eval_expr(e, resolver).to_number().ok()).unwrap_or(1.0).max(0.0) as usize;
            let chars: Vec<char> = s.chars().collect();
            let start = chars.len().saturating_sub(n);
            Value::Text(chars[start..].iter().collect())
        }
        "MID" => {
            let s = match require_text(args, 0, resolver) { Ok(s) => s, Err(e) => return Value::Error(e) };
            let start = match require_num(args, 1, resolver) { Ok(n) if n >= 1.0 => n as usize - 1, _ => return Value::Error(CalcError::Value) };
            let len = match require_num(args, 2, resolver) { Ok(n) if n >= 0.0 => n as usize, _ => return Value::Error(CalcError::Value) };
            Value::Text(s.chars().skip(start).take(len).collect())
        }
        "LEN" => match require_text(args, 0, resolver) {
            Ok(s) => Value::Number(s.chars().count() as f64),
            Err(e) => Value::Error(e),
        },
        "LOWER" => match require_text(args, 0, resolver) {
            Ok(s) => Value::Text(s.to_lowercase()),
            Err(e) => Value::Error(e),
        },
        "UPPER" => match require_text(args, 0, resolver) {
            Ok(s) => Value::Text(s.to_uppercase()),
            Err(e) => Value::Error(e),
        },
        "PROPER" => match require_text(args, 0, resolver) {
            Ok(s) => {
                let mut out = String::new();
                let mut cap = true;
                for c in s.chars() {
                    if c.is_alphabetic() {
                        if cap { out.extend(c.to_uppercase()); } else { out.extend(c.to_lowercase()); }
                        cap = false;
                    } else {
                        out.push(c);
                        cap = true;
                    }
                }
                Value::Text(out)
            }
            Err(e) => Value::Error(e),
        },
        "TRIM" => match require_text(args, 0, resolver) {
            Ok(s) => Value::Text(s.split_whitespace().collect::<Vec<_>>().join(" ")),
            Err(e) => Value::Error(e),
        },
        "SUBSTITUTE" => {
            if args.len() < 3 { return Value::Error(CalcError::Value); }
            let s = match require_text(args, 0, resolver) { Ok(s) => s, Err(e) => return Value::Error(e) };
            let old = match require_text(args, 1, resolver) { Ok(s) => s, Err(e) => return Value::Error(e) };
            let new = match require_text(args, 2, resolver) { Ok(s) => s, Err(e) => return Value::Error(e) };
            Value::Text(s.replace(&old, &new))
        }
        "FIND" | "SEARCH" => {
            if args.len() < 2 { return Value::Error(CalcError::Value); }
            let needle = match require_text(args, 0, resolver) { Ok(s) => s, Err(e) => return Value::Error(e) };
            let hay = match require_text(args, 1, resolver) { Ok(s) => s, Err(e) => return Value::Error(e) };
            let (n, h) = if name == "SEARCH" { (needle.to_lowercase(), hay.to_lowercase()) } else { (needle, hay) };
            match h.find(&n) {
                Some(idx) => Value::Number((h[..idx].chars().count() + 1) as f64),
                None => Value::Error(CalcError::Value),
            }
        }
        "VALUE" => match require_text(args, 0, resolver) {
            Ok(s) => parse_numeric_text(&s).map(Value::Number).unwrap_or(Value::Error(CalcError::Value)),
            Err(e) => Value::Error(e),
        },
        "REPT" => {
            let s = match require_text(args, 0, resolver) { Ok(s) => s, Err(e) => return Value::Error(e) };
            let n = match require_num(args, 1, resolver) { Ok(n) if n >= 0.0 => (n as usize).min(1000), _ => return Value::Error(CalcError::Value) };
            Value::Text(s.repeat(n))
        }
        "EXACT" => {
            let a = match require_text(args, 0, resolver) { Ok(s) => s, Err(e) => return Value::Error(e) };
            let b = match require_text(args, 1, resolver) { Ok(s) => s, Err(e) => return Value::Error(e) };
            Value::Bool(a == b)
        }

        // --- Financial ---
        "PMT" => num_res((|| {
            let rate = require_num(args, 0, resolver)?;
            let nper = require_num(args, 1, resolver)?;
            let pv = require_num(args, 2, resolver)?;
            let fv = args.get(3).and_then(|e| eval_expr(e, resolver).to_number().ok()).unwrap_or(0.0);
            if nper == 0.0 { return Err(CalcError::Num); }
            if rate == 0.0 {
                Ok(-(pv + fv) / nper)
            } else {
                let p = (1.0 + rate).powf(nper);
                Ok(-rate * (pv * p + fv) / (p - 1.0))
            }
        })()),
        "FV" => num_res((|| {
            let rate = require_num(args, 0, resolver)?;
            let nper = require_num(args, 1, resolver)?;
            let pmt = require_num(args, 2, resolver)?;
            let pv = args.get(3).and_then(|e| eval_expr(e, resolver).to_number().ok()).unwrap_or(0.0);
            if rate == 0.0 {
                Ok(-pv - pmt * nper)
            } else {
                let p = (1.0 + rate).powf(nper);
                Ok(-pv * p - pmt * (p - 1.0) / rate)
            }
        })()),
        "PV" => num_res((|| {
            let rate = require_num(args, 0, resolver)?;
            let nper = require_num(args, 1, resolver)?;
            let pmt = require_num(args, 2, resolver)?;
            let fv = args.get(3).and_then(|e| eval_expr(e, resolver).to_number().ok()).unwrap_or(0.0);
            if rate == 0.0 {
                Ok(-fv - pmt * nper)
            } else {
                let p = (1.0 + rate).powf(nper);
                Ok(-(fv + pmt * (p - 1.0) / rate) / p)
            }
        })()),
        "NPV" => num_res((|| {
            let rate = require_num(args, 0, resolver)?;
            let flows = collect_numbers(&args[1..], resolver)?;
            Ok(flows.iter().enumerate().map(|(i, cf)| cf / (1.0 + rate).powi((i + 1) as i32)).sum())
        })()),

        // --- Info ---
        "ISBLANK" => Value::Bool(args.first().map(|a| eval_expr(a, resolver).is_empty()).unwrap_or(true)),
        "ISNUMBER" => Value::Bool(args.first().map(|a| matches!(eval_expr(a, resolver), Value::Number(_))).unwrap_or(false)),
        "ISTEXT" => Value::Bool(args.first().map(|a| matches!(eval_expr(a, resolver), Value::Text(_))).unwrap_or(false)),
        "ISERROR" => Value::Bool(args.first().map(|a| matches!(eval_expr(a, resolver), Value::Error(_))).unwrap_or(false)),
        "ISNA" => Value::Bool(args.first().map(|a| matches!(eval_expr(a, resolver), Value::Error(CalcError::Na))).unwrap_or(false)),
        "ISLOGICAL" => Value::Bool(args.first().map(|a| matches!(eval_expr(a, resolver), Value::Bool(_))).unwrap_or(false)),

        _ => Value::Error(CalcError::Name),
    }
}

#[cfg(test)]
#[allow(dead_code)]
pub struct CycleGuard<'a> {
    pub visiting: &'a mut std::collections::HashSet<CellPos>,
    pub pos: CellPos,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    struct MapResolver {
        cells: HashMap<CellPos, Value>,
    }

    impl CellResolver for MapResolver {
        fn get_cell(&mut self, pos: CellPos) -> Value {
            self.cells.get(&pos).cloned().unwrap_or(Value::Empty)
        }
    }

    fn eval(expr: &str, data: &[(&str, Value)]) -> Value {
        let mut cells = HashMap::new();
        for (k, v) in data {
            cells.insert(CellPos::parse_a1(k).unwrap(), v.clone());
        }
        let mut r = MapResolver { cells };
        eval_formula(expr, &mut r)
    }

    #[test]
    fn arithmetic_and_precedence() {
        assert_eq!(eval("=1+2*3", &[]), Value::Number(7.0));
        assert_eq!(eval("=(1+2)*3", &[]), Value::Number(9.0));
        assert_eq!(eval("=2^3^2", &[]), Value::Number(512.0));
        assert_eq!(eval("=50%", &[]), Value::Number(0.5));
        assert_eq!(eval("=10/0", &[]), Value::Error(CalcError::Div0));
    }

    #[test]
    fn sum_avg_and_lisbon_per_day() {
        let data = [
            ("D2", Value::Number(612.0)),
            ("D3", Value::Number(48.0)),
            ("D4", Value::Number(95.0)),
            ("D5", Value::Number(70.0)),
            ("D6", Value::Number(110.0)),
            ("D7", Value::Number(38.0)),
            ("D8", Value::Number(0.0)),
            ("D9", Value::Number(973.0)),
        ];
        assert_eq!(eval("=SUM(D2:D8)", &data), Value::Number(973.0));
        let per_day = eval("=ROUND(D9/9, 2)", &data);
        assert_eq!(per_day, Value::Number(108.11));
        assert_eq!(eval("=COUNT(D2:D8)", &data), Value::Number(7.0));
        assert_eq!(eval("=MAX(D2:D8)", &data), Value::Number(612.0));
        assert_eq!(eval("=MIN(D2:D8)", &data), Value::Number(0.0));
    }

    #[test]
    fn logic_lookup_and_conditional() {
        let data = [
            ("A1", Value::Text("Booked".into())),
            ("A2", Value::Text("To book".into())),
            ("A3", Value::Text("Booked".into())),
            ("B1", Value::Number(100.0)),
            ("B2", Value::Number(50.0)),
            ("B3", Value::Number(200.0)),
        ];
        assert_eq!(eval(r#"=COUNTIF(A1:A3, "Booked")"#, &data), Value::Number(2.0));
        assert_eq!(eval(r#"=SUMIF(A1:A3, "Booked", B1:B3)"#, &data), Value::Number(300.0));
        assert_eq!(eval(r#"=IF(B1>80, "High", "Low")"#, &data), Value::Text("High".into()));
        assert_eq!(eval(r#"=IFERROR(1/0, 42)"#, &data), Value::Number(42.0));
        assert_eq!(eval(r#"=VLOOKUP("To book", A1:B3, 2, FALSE)"#, &data), Value::Number(50.0));
    }

    #[test]
    fn ref_shifting() {
        assert_eq!(shift_formula_refs("=SUM(D2:D8)+$A$1", 1, 2), "=SUM(E4:E10)+$A$1");
        assert_eq!(shift_formula_refs("=A1*B2", 0, 1), "=A2*B3");
    }
}
