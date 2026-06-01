use std::cell::RefCell;
use std::rc::{Rc, Weak};

pub fn sol() {
    let item = 19;
    let ary = [1, 5, 6, 7, 9, 10, 13, 16, 17, 19, 21];
    let mut left_pivot = 0;
    let mut right_pivot = ary.len();
    loop {
        if left_pivot == right_pivot {
            println!("couldnt find the element");
            return;
        }
        let pivot = (left_pivot + right_pivot) / 2;
        if ary[pivot] == item {
            println!("found item at {}", pivot);
            return;
        } else if ary[pivot] > item {
            right_pivot = pivot;
        } else if ary[pivot] < item {
            left_pivot = pivot + 1;
        }
    }
}
