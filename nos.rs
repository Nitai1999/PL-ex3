use crate::ast::*;
use crate::semantics::*;

// The main Natural Operational Semantics function:
// nos: (Stm, State) -> State
pub fn nos(c: (Stm, State)) -> State {
    let (stm, state) = c;

    match stm {
        // Assignment: [ass]
        Stm::Ass(x, e) => update(&x, &e, &state),

        // Skip: [skip]
        Stm::Skip => state,

        // Composition: [comp]
        // <S1, s> -> s',  <S2, s'> -> s''  gives  <S1;S2, s> -> s''
        Stm::Comp(s1, s2) => {
            let s_prime = nos((*s1, state));
            nos((*s2, s_prime))
        }

        // If: [if_tt] and [if_ff]
        Stm::If(b, s1, s2) => {
            if is_tt(&solve_b(&b, &state)) {
                nos((*s1, state))
            } else {
                nos((*s2, state))
            }
        }

        // While: [while_tt] and [while_ff]
        Stm::While(b, body) => {
            if is_tt(&solve_b(&b, &state)) {
                // [while_tt]: <S, s> -> s',  <while b do S, s'> -> s''
                //             gives <while b do S, s> -> s''
                let s_prime = nos(((*body).clone(), state));
                nos((Stm::While(b, body), s_prime))
            } else {
                // [while_ff]: <while b do S, s> -> s
                state
            }
        }

        // DoWhile: [do-while_tt] and [do-while_ff]
        Stm::DoWhile(body, b) => {
            // Execute S at least once: <S, s> -> s'
            let s_prime = nos(((*body).clone(), state));
            if is_tt(&solve_b(&b, &s_prime)) {
                // [do-while_tt]: B[b]s' = tt, <Do S while b, s'> -> s''
                nos((Stm::DoWhile(body, b), s_prime))
            } else {
                // [do-while_ff]: B[b]s' = ff, return s'
                s_prime
            }
        }
    }
}