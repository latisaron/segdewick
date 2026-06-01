use std::fmt::Alignment::Left;

use crate::common::naive_binary_search_tree::NaiveBinarySearchTree;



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

pub fn insert_into_nbst(
    nbst: &mut NaiveBinarySearchTree,
    ary: &Vec::<i32>,
    left_pivot: usize,
    right_pivot: usize,
) {
    if left_pivot == right_pivot {
        return;
    }
    let pivot = (left_pivot + right_pivot) / 2;
    nbst.insert(ary[pivot]);
    insert_into_nbst(nbst, ary, left_pivot, pivot);
    insert_into_nbst(nbst, ary, pivot + 1, right_pivot);
}

pub fn cache_line_optimized_sol() {
    let item = 19;

    let mut nbst = NaiveBinarySearchTree::new();
    let ary = vec![1, 5, 6, 7, 9, 10, 13, 16, 17, 19, 21];
    let left_pivot = 0;
    let right_pivot = ary.len();
    insert_into_nbst(&mut nbst, &ary, left_pivot, right_pivot);
    println!("{:?}", nbst.traverse_in_order());

    let mut optimized_ary = nbst.traverse_bfs_complete();
    optimized_ary.insert(0, 0);
    println!("{:?}", optimized_ary);

    let mut index = 1;
    loop {
        if index >= optimized_ary.len() {
            println!("Item could not be found.");
            break;
        }

        if optimized_ary[index] == item {
            println!("found item at {} !", index);
            break;
        } else if optimized_ary[index] > item {
            index = index * 2;
        } else {
            index = index * 2 + 1;
        }
    }
}
