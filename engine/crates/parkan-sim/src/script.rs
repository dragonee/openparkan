//! A behaviour script run the way `ai.dll`'s interpreter runs it: the one each clan's
//! SuperAI embeds. See `docs/15-behaviour/`, "How a handler runs", "Blocks" and
//! "The jumps", and `docs/34-progression/` for when the engine runs which handler.
//!
//! The interpreter owns the script's variables, so they keep their values from one
//! run to the next. A call reaches the engine through [`Host`]: function *n* of the
//! 73-slot table, handed its node's operands to fetch and write as it likes.

use parkan_formats::FormatError;
use parkan_formats::scr::{self, Node, Script, Variable};
use serde::{Deserialize, Serialize};

/// How many slots the function table has; a call's `head[0]` indexes it.
pub const FUNCTION_TABLE: usize = 73;
/// The node index a switch leaves (`ai.dll:0x10012242`): one step on it is
/// [`RERUN`], which ends the handler and runs the one the switch named.
const SWITCHED: i32 = 0x00FF_FFFE;
/// A handler that stops on this node index runs again, from node 0, as whichever
/// handler is current (`0x10011fff`, `0x10011f2f`).
const RERUN: i32 = 0x00FF_FFFF;
/// Nodes one [`Interpreter::run`] steps through before it gives up. The game has no
/// such guard: a script that loops for ever hangs it. No shipped script comes near.
pub const MAX_STEPS: usize = 1_000_000;

/// A variable's type tag (`ai.dll:0x10037688`): 1 `int`, 2 `BOOL`, 3 `float`,
/// 5 `DWORD`. `void` and `char*` are declared by no shipped script.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Type {
    Int,
    Bool,
    Float,
    Dword,
}

impl Type {
    pub fn from_name(name: &str) -> Option<Type> {
        Some(match name {
            "int" => Type::Int,
            "BOOL" => Type::Bool,
            "float" => Type::Float,
            "DWORD" => Type::Dword,
            _ => return None,
        })
    }
}

/// A value truncated toward zero to 64 bits, low word kept (`_ftol`, `0x1001df70`);
/// out of range it is the x87's indefinite integer, whose low word is 0.
fn truncate(f: f64) -> u32 {
    // 2^63: the first float no i64 holds.
    if f.is_finite() && f.abs() < 9_223_372_036_854_775_808.0 { f.trunc() as i64 as u32 } else { 0 }
}

/// A value of the x87's own width truncated the same way: what a handler's `_ftol` makes of a
/// sum, a product or a root it never stored as a float.
pub fn ftol_wide(f: f64) -> u32 {
    truncate(f)
}

/// A float truncated the same way, which is how the getters and setters read one, and how
/// every handler that measures a strength leaves it: in the result slot, or through the
/// `DWORD` setter into its "out" operand (docs/15, "What a strength is").
pub fn ftol(f: f32) -> u32 {
    truncate(f64::from(f))
}

/// One variable: its type and its four bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Var {
    pub ty: Type,
    pub bits: u32,
}

impl Var {
    /// Its value as a `DWORD` (`0x10013570`): a float truncated, a `BOOL` 0 or 1.
    pub fn dword(&self) -> u32 {
        match self.ty {
            Type::Int | Type::Dword => self.bits,
            Type::Bool => u32::from(self.bits != 0),
            Type::Float => ftol(f32::from_bits(self.bits)),
        }
    }

    /// Its value as a float (`0x10013190`): an `int` signed, a `DWORD` unsigned.
    pub fn float(&self) -> f32 {
        match self.ty {
            Type::Int => self.bits as i32 as f32,
            Type::Bool => f32::from(u8::from(self.bits != 0)),
            Type::Float => f32::from_bits(self.bits),
            Type::Dword => self.bits as f32,
        }
    }

    /// Set from a `DWORD` (`0x10013770`, `0x10012fe0`).
    pub fn set_dword(&mut self, w: u32) {
        self.bits = match self.ty {
            Type::Int | Type::Dword => w,
            Type::Bool => u32::from(w != 0),
            Type::Float => (w as f32).to_bits(),
        };
    }

    /// Set from a float (`0x10013650`, `0x10012c00`): an integer takes it truncated,
    /// a `BOOL` whether it compares unequal to 0.
    pub fn set_float(&mut self, f: f32) {
        self.bits = match self.ty {
            Type::Int | Type::Dword => ftol(f),
            Type::Bool => u32::from(!(f == 0.0 || f.is_nan())),
            Type::Float => f.to_bits(),
        };
    }

    /// A declaration's starting value, as the loader's setter makes it from the text
    /// (`ai.dll:0x100137f0`, switching on the type at `0x10013a64`): a `DWORD` through
    /// `strtoul` with base 0, an `int` through `atol`, a float through `atof` and stored as four
    /// bytes, a `BOOL` from `TRUE` or `FALSE` (docs/15, "How a default becomes a value").
    ///
    /// STAND-IN: docs/15-behaviour/evidence/scripts.md#how-a-default-becomes-a-value -- a `BOOL` whose
    /// text is neither `TRUE` nor `FALSE` is reported and left as the allocator gave its four
    /// bytes (`0x10013938`); here it is 0. No shipped declaration is a `BOOL`.
    pub fn declared(ty: Type, default: &str) -> Var {
        let bits = match ty {
            Type::Dword => crt::strtoul(default),
            Type::Int => crt::atol(default) as u32,
            Type::Float => (crt::atof(default) as f32).to_bits(),
            Type::Bool => u32::from(default.trim() == "TRUE"),
        };
        Var { ty, bits }
    }
}

/// The three conversions of the C runtime `ai.dll` links in that its loader and its formula
/// parser lean on, in the C locale (docs/15, "How a default becomes a value").
mod crt {
    /// C's white space: the tab to the carriage return, and the space.
    fn space(c: u8) -> bool {
        c == b' ' || (0x09..=0x0d).contains(&c)
    }

    fn skip_space(text: &[u8]) -> &[u8] {
        let n = text.iter().take_while(|&&c| space(c)).count();
        &text[n..]
    }

    /// `strtoul(text, NULL, 0)` (`ai.dll:0x10020cb0` through `0x10020fe0`): white space, one
    /// sign, then base 16 after `0x` or `0X`, base 8 after any other leading `0`, else base 10,
    /// to the first character that is no digit of the base. No digit is 0; a value past 32
    /// bits is `0xFFFFFFFF`; and a `-` negates the word, that one included.
    pub fn strtoul(text: &str) -> u32 {
        let mut b = skip_space(text.as_bytes());
        let negative = b.first() == Some(&b'-');
        if matches!(b.first(), Some(b'-' | b'+')) {
            b = &b[1..];
        }
        let base = match b {
            [b'0', b'x' | b'X', ..] => {
                b = &b[2..];
                16
            }
            [b'0', ..] => 8,
            _ => 10,
        };
        let (mut n, mut any, mut over) = (0_u32, false, false);
        for &c in b {
            let digit = match c {
                b'0'..=b'9' => u32::from(c - b'0'),
                b'a'..=b'z' => u32::from(c - b'a') + 10,
                b'A'..=b'Z' => u32::from(c - b'A') + 10,
                _ => break,
            };
            if digit >= base {
                break;
            }
            any = true;
            match n.checked_mul(base).and_then(|m| m.checked_add(digit)) {
                Some(m) => n = m,
                None => over = true,
            }
        }
        if !any {
            return 0;
        }
        if over {
            n = u32::MAX;
        }
        if negative { n.wrapping_neg() } else { n }
    }

    /// `atol` (`ai.dll:0x10020b70`): white space, one sign, the decimal digits, the total taken
    /// ten times over with no test of overflow.
    pub fn atol(text: &str) -> i32 {
        let mut b = skip_space(text.as_bytes());
        let negative = b.first() == Some(&b'-');
        if matches!(b.first(), Some(b'-' | b'+')) {
            b = &b[1..];
        }
        let total = b
            .iter()
            .take_while(|c| c.is_ascii_digit())
            .fold(0_i32, |t, &c| t.wrapping_mul(10).wrapping_add(i32::from(c - b'0')));
        if negative { total.wrapping_neg() } else { total }
    }

    /// `atof` (`ai.dll:0x10020af0`): white space, then the runtime's decimal scanner
    /// (`0x10030c60`) -- a sign, digits, a point, digits, and an exponent that `e`, `E`, `d` or
    /// `D` begins (`0x100316ba`) -- and nothing after it; no digit is 0. No `inf`, no `nan`, no
    /// hexadecimal. The scanner's own way to a double, through a 12-byte intermediate, is taken
    /// as the correctly rounded one.
    pub fn atof(text: &str) -> f64 {
        let b = skip_space(text.as_bytes());
        let mut i = 0;
        let mut out = String::new();
        if let Some(&c @ (b'-' | b'+')) = b.first() {
            out.push(char::from(c));
            i = 1;
        }
        let digits = |i: &mut usize, out: &mut String| {
            let start = *i;
            while let Some(&c) = b.get(*i).filter(|c| c.is_ascii_digit()) {
                out.push(char::from(c));
                *i += 1;
            }
            *i - start
        };
        let mut mantissa = digits(&mut i, &mut out);
        if b.get(i) == Some(&b'.') {
            out.push('.');
            i += 1;
            mantissa += digits(&mut i, &mut out);
        }
        if mantissa == 0 {
            return 0.0;
        }
        if matches!(b.get(i), Some(b'e' | b'E' | b'd' | b'D')) {
            let mut j = i + 1;
            let mut exponent = String::from("e");
            if let Some(&c @ (b'-' | b'+')) = b.get(j) {
                exponent.push(char::from(c));
                j += 1;
            }
            if digits(&mut j, &mut exponent) > 0 {
                out.push_str(&exponent);
            }
        }
        out.parse().unwrap_or(0.0)
    }
}

/// A call's operands, which the function fetches and writes itself.
pub struct Args<'a> {
    operands: &'a [i32],
    vars: &'a mut [Var],
    names: &'a [String],
}

impl Args<'_> {
    pub fn len(&self) -> usize {
        self.operands.len()
    }

    /// The name of the variable operand `i` is. Function 2 reads it: a raise looks its
    /// handler pair up by the name of the variable its first operand names
    /// (`ai.dll:0x1000f6d0`), not by the code's value.
    pub fn name(&self, i: usize) -> Option<&str> {
        let at = usize::try_from(*self.operands.get(i)?).ok()?;
        self.names.get(at).map(String::as_str)
    }

    pub fn is_empty(&self) -> bool {
        self.operands.is_empty()
    }

    /// Operand `i` as written: a variable index.
    pub fn index(&self, i: usize) -> Option<i32> {
        self.operands.get(i).copied()
    }

    /// The variable operand `i` names.
    pub fn var(&self, i: usize) -> Option<Var> {
        let at = usize::try_from(*self.operands.get(i)?).ok()?;
        self.vars.get(at).copied()
    }

    fn var_mut(&mut self, i: usize) -> Option<&mut Var> {
        let at = usize::try_from(*self.operands.get(i)?).ok()?;
        self.vars.get_mut(at)
    }

    /// Operand `i` as a `DWORD`, or 0 where there is none.
    pub fn dword(&self, i: usize) -> u32 {
        self.var(i).map_or(0, |v| v.dword())
    }

    /// Operand `i` as a float, or 0 where there is none.
    pub fn float(&self, i: usize) -> f32 {
        self.var(i).map_or(0.0, |v| v.float())
    }

    /// Write operand `i`, as functions 18, 19, 25 and the others marked "out" do.
    pub fn set_dword(&mut self, i: usize, w: u32) {
        if let Some(v) = self.var_mut(i) {
            v.set_dword(w);
        }
    }

    pub fn set_float(&mut self, i: usize, f: f32) {
        if let Some(v) = self.var_mut(i) {
            v.set_float(f);
        }
    }
}

/// What the script's calls reach: the engine below the SuperAI.
pub trait Host {
    /// Run function `function` of the table on `args`, and return what it leaves in
    /// the result slot, which is cleared to 0 before every call (`0x100122c2`). A
    /// function answering a float leaves its bits: return `value.to_bits()`.
    fn call(&mut self, function: i32, args: &mut Args<'_>) -> u32;
}

/// One of the evaluator's thirteen operators (`ai.dll:0x10047c70`, 13 records the count at
/// `0x10047c68` gives, `0x110` bytes each): its symbol, how many operands it takes, whether it
/// is one of the four functions that must be followed by a bracket, and its priority.
struct Operator {
    symbol: u8,
    arity: u8,
    function: bool,
    priority: u8,
}

const OPERATORS: [Operator; 13] = [
    Operator { symbol: b'+', arity: 2, function: false, priority: 1 },
    Operator { symbol: b'-', arity: 2, function: false, priority: 1 },
    Operator { symbol: b'*', arity: 2, function: false, priority: 2 },
    Operator { symbol: b'/', arity: 2, function: false, priority: 2 },
    Operator { symbol: b'^', arity: 2, function: false, priority: 3 },
    Operator { symbol: b'&', arity: 2, function: false, priority: 2 },
    Operator { symbol: b'|', arity: 2, function: false, priority: 1 },
    Operator { symbol: b'-', arity: 1, function: false, priority: 1 },
    Operator { symbol: b'!', arity: 1, function: false, priority: 1 },
    Operator { symbol: b'N', arity: 1, function: true, priority: 100 },
    Operator { symbol: b'S', arity: 1, function: true, priority: 100 },
    Operator { symbol: b'B', arity: 1, function: true, priority: 100 },
    Operator { symbol: b'A', arity: 1, function: true, priority: 100 },
];

/// Subtraction, and the Sign change the parser makes of it where no operand stands before it.
const SUBTRACTION: usize = 1;
const SIGN_CHANGE: usize = 7;

/// A step of a parsed formula, the postfix the evaluator runs (`ai.dll:0x10015b30`).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
enum Step {
    /// A literal, kept as the parser stores `atof`'s double, in four bytes (`0x100159f0`).
    Number(f32),
    Var(usize),
    /// An operator, by its index in [`OPERATORS`].
    Op(usize),
}

/// What waits on the parser's operator stack.
#[derive(Clone, Copy, PartialEq)]
enum Pending {
    Op(usize),
    Open,
}

/// The byte compares of the tokeniser are signed, so every byte from `0x80` up is at or below
/// a space with the rest.
fn blank(c: u8) -> bool {
    (c as i8) <= 0x20
}

/// The next token of `b` from `i`, and where the one after it starts (`ai.dll:0x100160a0`).
/// Blanks are skipped before and after it. A number starts with a digit and runs over digits,
/// one point, an `e` or `E` after which a point may come again, and a sign only straight after
/// the `e`; one that starts with a point takes nothing, the point counting as already seen. A
/// byte from `!` to `/`, a `^` or a `|` is a token of its own. Anything else starts a name,
/// which runs over `A` to `z` -- `[`, `\`, `]`, `^`, `_` and the backquote among them -- and the
/// digits; one that starts with any other byte takes nothing.
fn token(b: &[u8], mut i: usize) -> (&[u8], usize) {
    while b.get(i).is_some_and(|&c| blank(c)) {
        i += 1;
    }
    let start = i;
    match b.get(i).copied().unwrap_or(0) {
        c if c.is_ascii_digit() || c == b'.' => {
            let (mut point, mut after_e) = (c == b'.', false);
            while let Some(&c) = b.get(i).filter(|&&c| !blank(c)) {
                if c.is_ascii_digit() {
                    after_e = false;
                } else if c == b'.' && !point {
                    (point, after_e) = (true, false);
                } else if c == b'e' || c == b'E' {
                    (point, after_e) = (false, true);
                } else if (c == b'+' || c == b'-') && after_e {
                    after_e = false;
                } else {
                    break;
                }
                i += 1;
            }
        }
        c if (!blank(c) && c < b'0') || c == b'^' || c == b'|' => i += 1,
        _ => {
            while b.get(i).is_some_and(|&c| (b'A'..=b'z').contains(&c) || c.is_ascii_digit()) {
                i += 1;
            }
        }
    }
    let end = i;
    while b.get(i).is_some_and(|&c| blank(c)) {
        i += 1;
    }
    (&b[start..end], i)
}

/// A formula parsed as `ai.dll:0x100152a0` parses it: a shunting-yard into postfix. Each token
/// is asked, in order, whether it is an operator -- one character, the first record whose
/// symbol it is, Subtraction made Sign change where no operand stands before it (`0x1001541e`)
/// -- a variable of `varset.var`, `(` or `)`, a name holding `TRUE` or `FALSE` anywhere, or a
/// number; else the parse fails, as it does on a `)` with no `(` beneath it.
///
/// The four functions, `N`, `S`, `B` and `A`, go on the operator stack as they come, popping
/// nothing, and the next token must be `(` (`0x1001543b`, `0x10015349`). Every other operator,
/// the unary two among them, first pops every operator on the stack whose priority is at least
/// its own (`0x100154c4`-`0x100155f8`). What is left goes to the output at the end, an unclosed
/// `(` passed over by the evaluator.
///
/// STAND-IN: docs/15-behaviour/evidence/scripts.md#the-parser-a-shunting-yard-and-four-functions -- a
/// formula the parse refuses, or one whose postfix leaves the evaluator short of an operand or
/// with other than one value, is refused here, where the game's value is memory it never
/// wrote (`0x10015d1e`, `0x10016025`, `0x1001235f`). A name is matched as written.
fn parse_formula(text: &str, names: &[String]) -> Option<Vec<Step>> {
    let b = text.split('\0').next().unwrap_or_default().as_bytes();
    let (mut out, mut stack) = (Vec::new(), Vec::new());
    let (mut after_operand, mut want_open) = (false, false);
    let mut i = 0;
    while i < b.len() {
        let (t, next) = token(b, i);
        i = next;
        if want_open {
            if t != b"(" {
                return None;
            }
            (want_open, after_operand) = (false, false);
            stack.push(Pending::Open);
            continue;
        }
        let symbol = match t {
            [c] => OPERATORS.iter().position(|o| o.symbol == *c),
            _ => None,
        };
        if let Some(mut op) = symbol {
            if op == SUBTRACTION && !after_operand {
                op = SIGN_CHANGE;
            }
            if OPERATORS[op].function {
                want_open = true;
            } else {
                while let Some(&Pending::Op(top)) = stack.last() {
                    if OPERATORS[top].priority < OPERATORS[op].priority {
                        break;
                    }
                    out.push(Step::Op(top));
                    stack.pop();
                }
            }
            stack.push(Pending::Op(op));
            after_operand = false;
            continue;
        }
        let holds = |word: &[u8]| t.windows(word.len()).any(|w| w == word);
        if let Some(v) = names.iter().position(|n| n.as_bytes() == t) {
            out.push(Step::Var(v));
        } else if t == b"(" {
            stack.push(Pending::Open);
            after_operand = false;
            continue;
        } else if t == b")" {
            loop {
                match stack.pop() {
                    Some(Pending::Op(op)) => out.push(Step::Op(op)),
                    Some(Pending::Open) => break,
                    None => return None,
                }
            }
        } else if holds(b"TRUE") {
            out.push(Step::Number(1.0));
        } else if holds(b"FALSE") {
            out.push(Step::Number(0.0));
        } else if t.first().is_some_and(u8::is_ascii_digit) {
            out.push(Step::Number(crt::atof(std::str::from_utf8(t).ok()?) as f32));
        } else {
            return None;
        }
        after_operand = true;
    }
    out.extend(stack.into_iter().rev().filter_map(|p| match p {
        Pending::Op(op) => Some(Step::Op(op)),
        Pending::Open => None,
    }));
    // The evaluator's stack, counted through: never short, one value at the end.
    let mut depth = 0_usize;
    for step in &out {
        depth = match *step {
            Step::Number(_) | Step::Var(_) => depth + 1,
            Step::Op(op) => depth.checked_sub(usize::from(OPERATORS[op].arity))? + 1,
        };
    }
    (depth == 1).then_some(out)
}

/// What the three arms that fold a value down to a flag test (`0x10015e53`,
/// `0x10015e82`, `0x10015eb1`, all *read*): the value through `_ftol` first, so
/// anything that truncates to zero -- 0.5, -0.9 -- is false.
fn truthy(v: f32) -> bool {
    ftol(v) != 0
}

fn flag(held: bool) -> f32 {
    if held { 1.0 } else { 0.0 }
}

/// One operator's arm (`ai.dll:0x10016064`, a 13-entry jump table, *read*), its operands
/// fetched from the evaluator's stack of 4-byte floats and its result stored back as one.
/// Every comparison is the x87's, so a NaN is unordered and falls to the arm's else.
fn apply(op: usize, l: f32, r: f32) -> f32 {
    match op {
        0 => l + r,
        1 => l - r,
        2 => l * r,
        // 3 Division tests the divisor against 0 first and answers 0 rather than dividing
        // (`0x10015e1f`), so no formula can raise an exception.
        3 => {
            if r == 0.0 || r.is_nan() {
                0.0
            } else {
                l / r
            }
        }
        // 4 Power, through the CRT's `pow` (`0x10021030`), in doubles.
        4 => f64::from(l).powf(f64::from(r)) as f32,
        // 5 And, 6 Or.
        5 => flag(truthy(l) && truthy(r)),
        6 => flag(truthy(l) || truthy(r)),
        // 7 Sign change: `fchs`.
        7 => -l,
        // 8 Not.
        8 => flag(!truthy(l)),
        // 9 Normalisator: 0 below -1, the ramp (x + 1)/2 between, 1 above 1.
        9 => {
            if l > 1.0 {
                1.0
            } else if l >= -1.0 {
                (l + 1.0) * 0.5
            } else {
                0.0
            }
        }
        // 10 Significator: the value itself, but only where it is positive.
        10 => {
            if l > 0.0 {
                l
            } else {
                0.0
            }
        }
        // 11 Booleanisator: positive, not merely non-zero.
        11 => flag(l > 0.0),
        // 12 Absolute.
        _ => l.abs(),
    }
}

/// A parsed formula run as the evaluator runs it (`ai.dll:0x10015b30`): a literal or a
/// variable pushed as a float, an operator taking its operands off the stack and leaving its
/// result, and the one value left at the end the formula's.
fn evaluate(formula: &[Step], vars: &[Var]) -> f32 {
    let mut stack: Vec<f32> = Vec::new();
    for step in formula {
        let value = match *step {
            Step::Number(n) => n,
            Step::Var(i) => vars.get(i).map_or(0.0, Var::float),
            Step::Op(op) => {
                let r = stack.pop().unwrap_or(0.0);
                if OPERATORS[op].arity == 2 {
                    let l = stack.pop().unwrap_or(0.0);
                    apply(op, l, r)
                } else {
                    apply(op, r, 0.0)
                }
            }
        };
        stack.push(value);
    }
    stack.pop().unwrap_or(0.0)
}

/// How an `if` compares (`0x1001203f`): 0 `<`, 1 `==`, 2 `>`, 3 `<=`, 4 `>=`, 5 `!=`.
/// Floats compare as the x87 does, so an unordered pair passes `<`, `==` and `<=`.
fn compare_floats(relation: i32, a: f32, b: f32) -> bool {
    let unordered = a.is_nan() || b.is_nan();
    match relation {
        0 => unordered || a < b,
        1 => unordered || a == b,
        2 => !unordered && a > b,
        3 => unordered || a <= b,
        4 => !unordered && a >= b,
        5 => !unordered && a != b,
        _ => false,
    }
}

fn compare_dwords(relation: i32, a: u32, b: u32) -> bool {
    match relation {
        0 => a < b,
        1 => a == b,
        2 => a > b,
        3 => a <= b,
        4 => a >= b,
        5 => a != b,
        _ => false,
    }
}

/// What a node leaves the stepping loop to do.
enum Flow {
    Next,
    Stop,
    /// Leave the running node index at this, for the step to move on from.
    Leave(i32),
}

/// A script loaded into its own interpreter: the script, its formulas, and a copy of
/// every `varset.var` variable at its declared value.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Interpreter {
    pub script: Script,
    names: Vec<String>,
    vars: Vec<Var>,
    formulas: Vec<Vec<Step>>,
    /// The condition bytes of the open blocks, innermost last (`+0x4c`).
    conditions: Vec<bool>,
    /// The running handler (`+0x40`).
    running: i32,
}

impl Interpreter {
    /// Load `script` with its `.fml` expressions against the variable table.
    pub fn new(script: Script, formulas: &[String], table: &[Variable]) -> Result<Self, FormatError> {
        let names: Vec<String> = table.iter().map(|v| v.name.clone()).collect();
        let vars = table
            .iter()
            .map(|v| {
                let ty = Type::from_name(&v.type_name).ok_or_else(|| {
                    FormatError::invalid(scr::VARSET, format!("{} has type {:?}", v.name, v.type_name))
                })?;
                Ok(Var::declared(ty, &v.default))
            })
            .collect::<Result<Vec<_>, FormatError>>()?;
        let formulas = formulas
            .iter()
            .enumerate()
            .map(|(i, f)| {
                parse_formula(f, &names)
                    .ok_or_else(|| FormatError::invalid("fml", format!("formula {i} does not parse: {f:?}")))
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self { script, names, vars, formulas, conditions: Vec::new(), running: 0 })
    }

    /// The handler of that name.
    pub fn handler(&self, name: &str) -> Option<usize> {
        self.script.handler(name)
    }

    /// The variable table's index of `name`.
    pub fn index_of(&self, name: &str) -> Option<usize> {
        self.names.iter().position(|n| n == name)
    }

    /// The variable called `name`, as it stands.
    pub fn get(&self, name: &str) -> Option<Var> {
        self.index_of(name).and_then(|i| self.vars.get(i)).copied()
    }

    /// `name` as a `DWORD`: how a caller looks up a constant such as `MESSAGE_INFO`.
    pub fn dword(&self, name: &str) -> Option<u32> {
        self.get(name).map(|v| v.dword())
    }

    pub fn float(&self, name: &str) -> Option<f32> {
        self.get(name).map(|v| v.float())
    }

    /// Write a variable the engine owns, such as `fDifficulty` or `dCurrentSender`.
    pub fn set_dword(&mut self, name: &str, w: u32) {
        if let Some(v) = self.index_of(name).and_then(|i| self.vars.get_mut(i)) {
            v.set_dword(w);
        }
    }

    pub fn set_float(&mut self, name: &str, f: f32) {
        if let Some(v) = self.index_of(name).and_then(|i| self.vars.get_mut(i)) {
            v.set_float(f);
        }
    }

    /// Run handler `handler` (`0x10011f10`) and every handler its switches pass to.
    ///
    /// STAND-IN: docs/15-behaviour/evidence/functions.md#how-a-handler-runs -- a node naming a variable,
    /// operand, formula or handler that does not exist has the executor read past its
    /// tables; here such a node does nothing, and a switch to no handler stops the run.
    pub fn run(&mut self, handler: usize, host: &mut dyn Host) {
        let Ok(start) = i32::try_from(handler) else { return };
        self.running = start;
        let mut steps = 0;
        while steps < MAX_STEPS && self.step_handler(host, &mut steps) {}
    }

    /// Run a handler by name; false when the script has none.
    pub fn run_named(&mut self, name: &str, host: &mut dyn Host) -> bool {
        let Some(h) = self.handler(name) else { return false };
        self.run(h, host);
        true
    }

    /// The running handler from node 0, with no block open (`0x10011fb0`). True when it
    /// ended on [`RERUN`], to run again as whichever handler is current.
    fn step_handler(&mut self, host: &mut dyn Host, steps: &mut usize) -> bool {
        self.conditions.clear();
        let Some(h) = usize::try_from(self.running).ok().filter(|&h| h < self.script.handlers.len()) else {
            return false;
        };
        let count = i32::try_from(self.script.handlers[h].nodes.len()).unwrap_or(i32::MAX);
        let mut node: i32 = 0;
        while node < count {
            if *steps >= MAX_STEPS {
                return false;
            }
            *steps += 1;
            let n = self.script.handlers[h].nodes[node as usize].clone();
            match self.execute(&n, host) {
                Flow::Stop => return false,
                Flow::Leave(at) => node = at,
                Flow::Next => {}
            }
            node = node.wrapping_add(1);
        }
        node == RERUN
    }

    /// A statement, jump or return acts only while the innermost block holds. Four of
    /// the executor's eight arms open with the same condition test -- the statement,
    /// goto, switch and return, table entries 0, 4, 5 and 6 (*read*). The constant's,
    /// entry 7, does not; nor does the label's, entry 3, which has nothing to guard.
    fn blocked(&self) -> bool {
        self.conditions.last() == Some(&false)
    }

    fn var(&self, index: i32) -> Option<Var> {
        usize::try_from(index).ok().and_then(|i| self.vars.get(i)).copied()
    }

    fn var_mut(&mut self, index: i32) -> Option<&mut Var> {
        usize::try_from(index).ok().and_then(|i| self.vars.get_mut(i))
    }

    /// One node (`0x10012020`), by its kind.
    fn execute(&mut self, n: &Node, host: &mut dyn Host) -> Flow {
        match n.kind() {
            scr::IF => {
                let holds = match (
                    n.operands.first().and_then(|&i| self.var(i)),
                    n.operands.get(1).and_then(|&i| self.var(i)),
                ) {
                    (Some(a), Some(b)) if a.ty == Type::Dword => {
                        compare_dwords(n.opcode, a.dword(), b.dword())
                    }
                    (Some(a), Some(b)) => compare_floats(n.opcode, a.float(), b.float()),
                    _ => false,
                };
                // The comparison runs even inside a false block -- it can read a
                // variable a suppressed constant clobbered -- but the byte it pushes is
                // forced to 0 there, so it cannot open a live one (`0x1001219f`).
                let enclosing = self.conditions.last().copied().unwrap_or(true);
                self.conditions.push(holds && enclosing);
                Flow::Next
            }
            // A spare end clamps at zero rather than going negative (`0x100121cb`).
            scr::END => {
                self.conditions.pop();
                Flow::Next
            }
            // Nothing: the arm pops its frame and returns (`0x10012376`). Five of the
            // corpus's 57 labels are reached only by falling into one.
            scr::LABEL => Flow::Next,
            scr::GOTO | scr::SWITCH | scr::RETURN if self.blocked() => Flow::Next,
            // A taken goto zeroes the open-block count before it sets the node
            // (`0x1001226e`), so a label inside an `if` lands at depth 0 and the `end`
            // behind it decrements to -1 and is clamped back.
            scr::GOTO => match n.operands.first() {
                Some(&target) => {
                    self.conditions.clear();
                    Flow::Leave(target.wrapping_sub(1))
                }
                None => Flow::Next,
            },
            scr::SWITCH => match n.operands.first() {
                Some(&handler) => {
                    self.conditions.clear();
                    self.running = handler;
                    Flow::Leave(SWITCHED)
                }
                None => Flow::Next,
            },
            scr::RETURN => Flow::Stop,
            scr::CONST => {
                // Written whatever the condition (`0x100121e2`): the one arm of the
                // eight that goes straight to the destination without testing the
                // condition byte. As a DWORD into a DWORD, and its bits through the
                // float setter into anything else.
                let word = n.source() as u32;
                if let Some(v) = self.var_mut(n.destination()) {
                    if v.ty == Type::Dword {
                        v.set_dword(word);
                    } else {
                        v.set_float(f32::from_bits(word));
                    }
                }
                Flow::Next
            }
            scr::STATEMENT if self.blocked() => Flow::Next,
            // A kind outside -1..6 runs as a statement with no condition test (`0x100122b5`).
            _ => {
                self.statement(n, host);
                Flow::Next
            }
        }
    }

    /// A call, a copy or a formula (`0x100122b5`).
    fn statement(&mut self, n: &Node, host: &mut dyn Host) {
        if n.calls() {
            let result = host.call(
                n.function(),
                &mut Args { operands: &n.operands, vars: &mut self.vars, names: &self.names },
            );
            // A float destination takes the result slot's bits as a float, any other
            // type takes it as a DWORD (`0x100122ea`).
            if let Some(v) = self.var_mut(n.destination()) {
                if v.ty == Type::Float {
                    v.set_float(f32::from_bits(result));
                } else {
                    v.set_dword(result);
                }
            }
        } else if n.source() != scr::NULL {
            // The variable is copied whole, its type with it (`0x10013a80`).
            if let (Some(source), Some(_)) = (self.var(n.source()), self.var(n.destination())) {
                *self.var_mut(n.destination()).expect("checked") = source;
            }
        } else if let Some(expr) = usize::try_from(n.trailer).ok().and_then(|i| self.formulas.get(i)) {
            let value = evaluate(expr, &self.vars);
            if let Some(v) = self.var_mut(n.destination()) {
                v.set_float(value);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use parkan_formats::scr::{Handler, NO_RELATION};

    fn table() -> Vec<Variable> {
        let v = |ty: &str, name: &str, default: &str| Variable {
            kind: "VAR".into(),
            type_name: ty.into(),
            name: name.into(),
            default: default.into(),
        };
        vec![
            v("DWORD", "d0", "0"),
            v("DWORD", "d1", "1"),
            v("DWORD", "ERROR", "0xffffffff"),
            v("float", "fDifficulty", "0.5"),
            v("DWORD", "dA", "0"),
            v("DWORD", "dB", "0"),
            v("float", "fT", "0"),
            v("DWORD", "MESSAGE_INFO", "0x1"),
        ]
    }

    const D0: i32 = 0;
    const D1: i32 = 1;
    const ERROR: i32 = 2;
    const F_DIFFICULTY: i32 = 3;
    const DA: i32 = 4;
    const DB: i32 = 5;
    const FT: i32 = 6;

    fn node(head: [i32; 4], opcode: i32, operands: &[i32], trailer: i32) -> Node {
        Node { head, opcode, operands: operands.to_vec(), trailer }
    }
    fn call(function: i32, dest: i32, operands: &[i32]) -> Node {
        node([function, dest, -1, scr::STATEMENT], NO_RELATION, operands, -1)
    }
    fn if_(relation: i32, a: i32, b: i32) -> Node {
        node([-1, -1, -1, scr::IF], relation, &[a, b], -1)
    }
    fn end() -> Node {
        node([-1, -1, -1, scr::END], NO_RELATION, &[], -1)
    }
    fn constant(dest: i32, value: i32) -> Node {
        node([-1, dest, value, scr::CONST], NO_RELATION, &[], -1)
    }
    fn formula(dest: i32, index: i32) -> Node {
        node([-1, dest, -1, scr::STATEMENT], NO_RELATION, &[], index)
    }
    fn jump(kind: i32, target: i32) -> Node {
        node([-1, -1, -1, kind], NO_RELATION, &[target], -1)
    }
    /// A label is bare: `head = (-1, -1, -1, 2)`, no operands, no trailer, on all 57.
    fn label() -> Node {
        node([-1, -1, -1, scr::LABEL], NO_RELATION, &[], -1)
    }

    fn interpreter(handlers: Vec<Vec<Node>>, formulas: &[&str]) -> Interpreter {
        let handlers = handlers
            .into_iter()
            .enumerate()
            .map(|(i, nodes)| Handler { name: format!("H{i}"), index: i as i32, nodes })
            .collect();
        let formulas: Vec<String> = formulas.iter().map(|f| f.to_string()).collect();
        Interpreter::new(Script { magic: scr::MAGIC, handlers }, &formulas, &table()).unwrap()
    }

    /// Records every call; function 1 answers its first operand plus one, function 2 a
    /// float, function 19 writes 7 into its first operand.
    #[derive(Default)]
    struct Calls(Vec<(i32, Vec<u32>)>);

    impl Host for Calls {
        fn call(&mut self, function: i32, args: &mut Args<'_>) -> u32 {
            self.0.push((function, (0..args.len()).map(|i| args.dword(i)).collect()));
            match function {
                1 => args.dword(0) + 1,
                2 => 2.75_f32.to_bits(),
                19 => {
                    args.set_dword(0, 7);
                    0
                }
                _ => 0,
            }
        }
    }

    #[test]
    fn a_block_runs_only_while_every_enclosing_condition_holds() {
        let mut i = interpreter(
            vec![vec![
                if_(1, D0, D1), // false
                if_(1, D0, D0), // true, but inside a false block
                call(30, -1, &[D1]),
                end(),
                end(),
                if_(0, D0, D1), // true
                call(31, -1, &[D0]),
                end(),
            ]],
            &[],
        );
        let mut calls = Calls::default();
        i.run(0, &mut calls);
        assert_eq!(calls.0, vec![(31, vec![0])]);
    }

    #[test]
    fn a_constant_lands_inside_a_false_block_and_a_spare_end_is_harmless() {
        let mut i =
            interpreter(vec![vec![end(), if_(1, D0, D1), constant(DA, 5), call(1, DB, &[D1]), end()]], &[]);
        i.run(0, &mut Calls::default());
        assert_eq!(i.dword("dA"), Some(5));
        assert_eq!(i.dword("dB"), Some(0));
    }

    #[test]
    fn a_dword_comparison_is_unsigned_and_a_float_one_is_not() {
        let mut i = interpreter(
            vec![vec![
                if_(2, ERROR, D1),
                constant(DA, 1),
                call(30, -1, &[]),
                end(),
                if_(0, FT, F_DIFFICULTY),
                call(31, -1, &[]),
                end(),
            ]],
            &[],
        );
        let mut calls = Calls::default();
        i.run(0, &mut calls);
        assert_eq!(calls.0.iter().map(|c| c.0).collect::<Vec<_>>(), [30, 31]);
    }

    #[test]
    fn a_result_is_written_by_the_destinations_type_and_operands_can_be_written() {
        let mut i = interpreter(
            vec![vec![call(1, DA, &[D1]), call(2, FT, &[]), call(2, DB, &[]), call(19, -1, &[DA])]],
            &[],
        );
        i.run(0, &mut Calls::default());
        assert_eq!(i.float("fT"), Some(2.75));
        // A float's bits land in a DWORD as they are.
        assert_eq!(i.dword("dB"), Some(2.75_f32.to_bits()));
        assert_eq!(i.dword("dA"), Some(7));
    }

    #[test]
    fn a_copy_takes_the_sources_type_and_a_formula_truncates_into_a_dword() {
        let copy = node([-1, DA, F_DIFFICULTY, scr::STATEMENT], NO_RELATION, &[], -1);
        let mut i = interpreter(
            vec![vec![copy, formula(DB, 0), formula(FT, 1), formula(FT, 2)]],
            &["20 + 55*fDifficulty", "( 2 - 3 )", "fT*2 - 1"],
        );
        i.run(0, &mut Calls::default());
        assert_eq!(i.get("dA"), Some(Var { ty: Type::Float, bits: 0.5_f32.to_bits() }));
        assert_eq!(i.dword("dB"), Some(47));
        assert_eq!(i.float("fT"), Some(-3.0));
    }

    #[test]
    fn goto_switch_and_return_move_the_run() {
        let mut i = interpreter(
            vec![
                vec![
                    jump(scr::GOTO, 2),
                    call(30, -1, &[]),
                    call(31, -1, &[]),
                    jump(scr::SWITCH, 1),
                    call(32, -1, &[]),
                ],
                vec![
                    call(33, -1, &[]),
                    if_(1, D0, D1),
                    jump(scr::RETURN, 0),
                    end(),
                    jump(scr::RETURN, 0),
                    call(34, -1, &[]),
                ],
            ],
            &[],
        );
        let mut calls = Calls::default();
        i.run(0, &mut calls);
        assert_eq!(calls.0.iter().map(|c| c.0).collect::<Vec<_>>(), [31, 33]);
    }

    #[test]
    fn variables_keep_their_values_from_one_run_to_the_next() {
        let mut i = interpreter(vec![vec![call(1, DA, &[DA])]], &[]);
        for _ in 0..3 {
            i.run(0, &mut Calls::default());
        }
        assert_eq!(i.dword("dA"), Some(3));
        assert_eq!(i.dword("MESSAGE_INFO"), Some(1));
    }

    #[test]
    fn a_goto_that_loops_is_cut_off() {
        let mut i = interpreter(vec![vec![jump(scr::GOTO, 0)]], &[]);
        i.run(0, &mut Calls::default());
    }

    #[test]
    fn a_formula_with_an_unknown_name_is_refused() {
        let script = Script { magic: scr::MAGIC, handlers: Vec::new() };
        assert!(Interpreter::new(script, &["nowhere + 1".to_string()], &table()).is_err());
    }

    /// `c5m1p`'s `PBM_BASE_DEFENCE_Start`: the whole body is one block, and the goto at
    /// node 3 lands on the label at node 9 -- which is inside it. The goto zeroes the
    /// open-block count, so the `end` behind the label clamps rather than going
    /// negative, and the next handler starts clean.
    #[test]
    fn a_goto_to_a_label_inside_a_block_leaves_no_block_open() {
        let mut i = interpreter(
            vec![vec![
                if_(1, D0, D0), // true: the handler's whole body
                jump(scr::GOTO, 3),
                call(30, -1, &[]), // skipped over
                label(),
                end(), // clamped: the goto already closed the block
                call(31, -1, &[]),
            ]],
            &[],
        );
        let mut calls = Calls::default();
        i.run(0, &mut calls);
        assert_eq!(calls.0.iter().map(|c| c.0).collect::<Vec<_>>(), [31]);
    }

    /// The five unaimed labels are `PBM_BUILDING_PROTECT_Continue`'s last node: reached
    /// by falling in from the node before, and doing nothing when it is.
    #[test]
    fn a_label_fallen_into_does_nothing() {
        let mut i = interpreter(vec![vec![call(30, -1, &[]), label()], vec![call(31, -1, &[])]], &[]);
        let mut calls = Calls::default();
        i.run(0, &mut calls);
        assert_eq!(calls.0.iter().map(|c| c.0).collect::<Vec<_>>(), [30]);
    }

    /// The thirteen operators, as their arms compute them, over the game's parse. Ten are never
    /// reached by a shipped formula, so only `+`, `-` and `*` are exercised in play.
    #[test]
    fn the_operators_are_the_evaluators() {
        let names: Vec<String> = table().iter().map(|v| v.name.clone()).collect();
        let value = |text: &str| evaluate(&parse_formula(text, &names).expect(text), &[]);
        assert_eq!(value("3 + 4"), 7.0);
        assert_eq!(value("3 - 4"), -1.0);
        assert_eq!(value("3 * 4"), 12.0);
        assert_eq!(value("3 / 4"), 0.75);
        assert_eq!(value("2 ^ 10"), 1024.0);
        // Division tests the divisor first and answers 0 rather than dividing.
        assert_eq!(value("3 / 0"), 0.0);
        assert_eq!(value("0 / 0"), 0.0);
        // And, Or and Not truncate first, so a fraction is false.
        assert_eq!(value("0.5 & 1"), 0.0);
        assert_eq!(value("2 & 1"), 1.0);
        assert_eq!(value("0.5 | 0.5"), 0.0);
        assert_eq!(value("0.5 | 1"), 1.0);
        assert_eq!(value("!0.5"), 1.0);
        assert_eq!(value("!1"), 0.0);
        // The four functions, each of one bracketed argument.
        assert_eq!(value("N(2)"), 1.0);
        assert_eq!(value("N(0)"), 0.5);
        assert_eq!(value("N(0 - 2)"), 0.0);
        assert_eq!(value("S(3)"), 3.0);
        assert_eq!(value("S(0 - 3)"), 0.0);
        assert_eq!(value("B(3)"), 1.0);
        assert_eq!(value("B(0 - 3)"), 0.0);
        assert_eq!(value("A(0 - 3)"), 3.0);
        // They bind tightest once their bracket closes.
        assert_eq!(value("N(0)*4 + 1"), 3.0);
        // The tokeniser's own two literals, and any name holding one.
        assert_eq!(value("TRUE + FALSE"), 1.0);
        assert_eq!(value("aTRUEb + 1"), 2.0);
        // Priority, and left to right among equals: `^` above `*` and `/` above `+` and `-`.
        assert_eq!(value("1 + 2 * 3 ^ 2"), 19.0);
        assert_eq!(value("1 + ( 2 * 3 ) ^ 2"), 37.0);
        assert_eq!(value("2 ^ 3 ^ 2"), 64.0);
        // A leading minus pops like a binary operator: it takes what follows at its priority.
        assert_eq!(value("-3 * 2"), -6.0);
        assert_eq!(value("-3 + 2"), -1.0);
        // The stack holds 4-byte floats: 2^24 + 1 is 2^24.
        assert_eq!(value("16777216 + 1"), 16_777_216.0);
    }

    /// What the game's parse refuses, and what its evaluator would run short on (docs/15, "The
    /// parser"): a function without its bracket, a unary minus or not after a binary operator
    /// of its priority or above, which pops the binary one before its operand, a number led by
    /// a point, a name running into `^`, a `)` with no `(`, two values left, and an empty
    /// formula.
    #[test]
    fn a_formula_the_game_could_not_evaluate_is_refused() {
        let names: Vec<String> = table().iter().map(|v| v.name.clone()).collect();
        for text in ["N 2", "N", "2 * -3", "2 * !1", "0 - -4", ".5", "fT^2", "", "1 + 2 )", "3 4"] {
            assert_eq!(parse_formula(text, &names), None, "{text:?}");
        }
        // An unclosed bracket goes to the output and the evaluator passes it over; `fT ^ 2` is a
        // power.
        assert_eq!(parse_formula("(( 1 + 2) * 3", &names).map(|f| evaluate(&f, &[])), Some(9.0));
        assert!(parse_formula("fT ^ 2", &names).is_some());
    }

    /// A `varset.var` default as the loader's setter converts it: `strtoul` with base 0 for a
    /// `DWORD`, `atol` for an `int`, `atof` for a float (docs/15, "How a default becomes a
    /// value").
    #[test]
    fn a_default_is_converted_as_the_c_runtime_converts_it() {
        let d = |text: &str| Var::declared(Type::Dword, text).bits;
        assert_eq!(d("0xffffffff"), u32::MAX);
        assert_eq!(d("0X10"), 16);
        assert_eq!(d("010"), 8, "a leading zero is octal");
        assert_eq!(d("08"), 0, "and stops at the 8");
        assert_eq!(d("  12abc"), 12);
        assert_eq!(d("1.5"), 1);
        assert_eq!(d("-1"), u32::MAX);
        assert_eq!(d("99999999999"), u32::MAX, "past 32 bits");
        assert_eq!(d("-99999999999"), 1, "that negated");
        assert_eq!(d("0x"), 0);
        assert_eq!(d("x"), 0);
        let i = |text: &str| Var::declared(Type::Int, text).bits as i32;
        assert_eq!(i("-42"), -42);
        assert_eq!(i("0x10"), 0, "decimal alone");
        assert_eq!(i("4294967297"), 1, "the total wraps");
        let f = |text: &str| Var::declared(Type::Float, text).float();
        assert_eq!(f("0.5"), 0.5);
        assert_eq!(f(" -1.25e2 "), -125.0);
        assert_eq!(f("2d3"), 2000.0, "a d begins an exponent");
        assert_eq!(f("1e"), 1.0);
        assert_eq!(f(".5"), 0.5);
        assert_eq!(f("0x10"), 0.0);
        assert_eq!(f("inf"), 0.0);
        assert_eq!(f("12abc"), 12.0);
        assert_eq!(Var::declared(Type::Bool, "TRUE").bits, 1);
        assert_eq!(Var::declared(Type::Bool, "FALSE").bits, 0);
    }
}
