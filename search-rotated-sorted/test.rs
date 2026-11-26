mod sol;
use crate::sol::Solution;
use std::process::ExitCode;
use std::vec::Vec;

struct Case {
    pub i1: Vec<i32>,
    pub i2: i32,
    pub o: i32,
}

pub fn main() -> ExitCode {
    let cases = [
        Case {i1: vec![4,5,6,7,0,1,2], i2: 0, o: 4},
        Case {i1: vec![4,5,6,7,0,1,2], i2: 3, o: -1},
        Case {i1: vec![1], i2: 0, o: -1},
        Case {i1: vec![1], i2: 1, o: 0},
        Case {i1: vec![1,3], i2: 3, o: 1},
        Case {i1: vec![5, 1, 3], i2: 3, o: 2},
    ];
    let mut errors = ExitCode::SUCCESS;
    for case in cases {
        let out = Solution::search(case.i1, case.i2);
        if out != case.o {
            eprintln!("[ERROR]: Expected {:?}, but got {:?}", case.o, out);
            errors = ExitCode::FAILURE;
            continue;
        }
        println!("SUCCESS");
    }
    return errors;
}
