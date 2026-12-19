#![no_std]
#![no_main]

extern crate user_lib;

use user_lib::write;

#[no_mangle]
fn main() -> i32 {
    let mut sum = 0;
    for i in 1..=10 {
        sum += i;
    }
    if sum == 55 {
        write(1, b"This is my new app for lab6.\n1 + ... + 10 = 55\n");
    } else {
        write(1, b"This is my new app for lab6.\n1 + ... + 10 = error\n");
    }
    0
}
