//! `lingua LANG validate [--json]`: loads and checks the package and prints each problem. Exit 1 when there is one.

use std::path::Path;

use crate::package;

pub fn run(dir: &Path, json: bool) -> i32 {
    match package::checked(dir) {
        Ok(_) => {
            package::print_problems(&[], json);
            0
        }
        Err(problems) => {
            package::print_problems(&problems, json);
            1
        }
    }
}
