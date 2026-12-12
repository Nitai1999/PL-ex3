use std::collections::HashMap;
use crate::ast::*;

// The 'state' is a map from variable name (String) to value (i32).
pub type State = HashMap<VarName, i32>;

// solve_a: AExp -> State -> i32
pub fn solve_a(e: &AExp, s: &State) -> i32 {
    match e {
        AExp::Num(m) => *m,
        // Default to 0 if the variable is not found
        AExp::Var(x) => *s.get(x).unwrap_or(&0),
        AExp::Add(e1, e2) => solve_a(e1, s) + solve_a(e2, s),
        AExp::Mult(e1, e2) => solve_a(e1, s) * solve_a(e2, s),
        AExp::Sub(e1, e2) => solve_a(e1, s) - solve_a(e2, s),
        AExp::Iand(e1, e2) => solve_a(e1, s) & solve_a(e2, s),
        AExp::Shl(e1, e2) => shift_left(solve_a(e1, s), solve_a(e2, s)),
        AExp::Shr(e1, e2) => shift_right(solve_a(e1, s), solve_a(e2, s)),
    }
}

// A[x << y]s = A[x]s * 2^(A[y]s)
// For 0 <= y < 32, Rust's `<<` on i32 is exactly x * 2^y (modulo 2^32).
// A shift by 32 or more multiplies by a multiple of 2^32, which is 0 modulo 2^32.
// A negative shift amount shifts the other way: x * 2^(-k) = x >> k.
fn shift_left(x: i32, y: i32) -> i32 {
    if y < 0 {
        shift_right(x, y.saturating_neg())
    } else if y >= 32 {
        0
    } else {
        x.wrapping_shl(y as u32)
    }
}

// A[x >> y]s = floor(A[x]s / 2^(A[y]s))
// For 0 <= y < 32, Rust's `>>` on i32 is an arithmetic shift, which is exactly
// floor(x / 2^y) (for negative x too, e.g. -7 >> 1 = -4 = floor(-3.5)).
// For y >= 32 the floor is 0 for x >= 0 and -1 for x < 0.
// A negative shift amount shifts the other way: x >> -k = x << k.
fn shift_right(x: i32, y: i32) -> i32 {
    if y < 0 {
        shift_left(x, y.saturating_neg())
    } else if y >= 32 {
        if x < 0 { -1 } else { 0 }
    } else {
        x >> y
    }
}

// BVal: truth values are represented as the strings "tt" and "ff".
pub type BVal = String;

pub fn tt() -> BVal {
    "tt".to_string()
}

pub fn ff() -> BVal {
    "ff".to_string()
}

// Converts a Rust bool to the matching truth value "tt" / "ff".
fn to_bval(b: bool) -> BVal {
    if b { tt() } else { ff() }
}

// Is this truth value "tt"?
pub fn is_tt(v: &BVal) -> bool {
    v == "tt"
}

// solve_b: BExp -> State -> BVal ("tt" or "ff")
pub fn solve_b(e: &BExp, s: &State) -> BVal {
    match e {
        BExp::True => tt(),
        BExp::False => ff(),
        BExp::Neg(e1) => to_bval(!is_tt(&solve_b(e1, s))),
        BExp::Beq(e1, e2) => to_bval(solve_b(e1, s) == solve_b(e2, s)),
        BExp::Aeq(e1, e2) => to_bval(solve_a(e1, s) == solve_a(e2, s)),
        BExp::Gte(e1, e2) => to_bval(solve_a(e1, s) >= solve_a(e2, s)),
        BExp::And(e1, e2) => to_bval(is_tt(&solve_b(e1, s)) && is_tt(&solve_b(e2, s))),
    }
}

// state update: to get a new state
pub fn update(x: &VarName, e: &AExp, s: &State) -> State {
    let mut new_state = s.clone();
    let value = solve_a(e, s);
    new_state.insert(x.clone(), value);
    new_state
}



// ----------- Test Cases States  --------
// Initial state s0 (x = 1)
pub fn s0() -> State {
    let mut s = HashMap::new();
    s.insert("x".to_string(), 1);
    s
}

// Initial state s1 (x = 5)
pub fn s1() -> State {
    let mut s = HashMap::new();
    s.insert("x".to_string(), 5);
    s
}

// Initial state s2 (x = 10, y = 5)
pub fn s2() -> State {
    let mut s = HashMap::new();
    s.insert("x".to_string(), 10);
    s.insert("y".to_string(), 5);
    s
}

// Initial state s3 (x = 5, y = 2) for test6
pub fn s3() -> State {
    let mut s = HashMap::new();
    s.insert("x".to_string(), 5);
    s.insert("y".to_string(), 2);
    s
}

// Initial state s4 (x = 40, count = 0) for test7
pub fn s4() -> State {
    let mut s = HashMap::new();
    s.insert("x".to_string(), 40);
    s.insert("count".to_string(), 0);
    s
}

// Initial state s5 (a = 13, b = 6, c = 0) for test8
pub fn s5() -> State {
    let mut s = HashMap::new();
    s.insert("a".to_string(), 13);
    s.insert("b".to_string(), 6);
    s.insert("c".to_string(), 0);
    s
}
