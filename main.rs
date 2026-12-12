// imports
mod ast;
mod semantics;
mod nos;

use ast::{Stm, test1, test2, test3, test4, test5, test6, test7, test8};
use semantics::{State, s0, s1, s3, s4, s5};
use nos::nos; 


fn main() {
    println!("--- Running Test Cases in Rust ---");
    
    // Helper to run a test and print the result for a specific variable
    let run_test = |test_name: &str, stm: Stm, initial_state: State, var: &str| {
        let final_state = nos((stm, initial_state)); 
        let value = final_state.get(var).unwrap_or(&0);
        println!("Test {} - {} = {}", test_name, var, value);
    };
    
    // test1 (Skip) starting with s0 (x=1) -> x=1
    run_test("test1", test1(), s0(), "x"); 
    
    // test2 (x=3; x=x+1) starting with s0 (x=1) -> x=4
    run_test("test2", test2(), s0(), "x"); 
    
    // test3 (If Neg(x==1)) starting with s0 (x=1). Neg(True) is False, so x=7
    run_test("test3", test3(), s0(), "x");
    
    // test4 (While loop, Factorial) starting with s1 (x=5) -> x=0
    run_test("test4", test4(), s1(), "x");

    // test4 (While loop, Factorial) starting with s1 (x=5) -> y=120
    run_test("test4", test4(), s1(), "y");

    // test5 (Section 5: bit-shift loop) starting with s0 (x=1) -> a=2688, b=0, c=0
    run_test("test5", test5(), s0(), "a");
    run_test("test5", test5(), s0(), "b");
    run_test("test5", test5(), s0(), "c");

    // test6 (DoWhile once + Shl) starting with s3 (x=5, y=2) -> x=20
    run_test("test6", test6(), s3(), "x");

    // test7 (DoWhile loop + Shr bit-length) starting with s4 (x=40, count=0) -> x=0, count=6
    run_test("test7", test7(), s4(), "x");
    run_test("test7", test7(), s4(), "count");

    // test8 (DoWhile + Iand + Shl + Shr, Russian peasant multiplication 13*6) starting with s5 -> c=78, a=104, b=0
    run_test("test8", test8(), s5(), "c");
    run_test("test8", test8(), s5(), "a");
    run_test("test8", test8(), s5(), "b");
}