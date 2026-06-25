use std::{
    cell::RefCell, fmt::Display, rc::{
        Rc,
        Weak,
    }
};

// 1. root is black
// 2. red cant have red as child
// 3. every path from a node to its descendants must have the same number of black nodes
// 4. all nil nodes are black
pub struct BTree<T>
where
    T: Eq,
    T: Ord,
    T: PartialEq,
    T: PartialOrd
{
    root: Option<Rc<RefCell<Node<T>>>>
}

impl<T> BTree<T>
where
    T: Eq,
    T: PartialEq,
    T: Ord,
    T: PartialOrd,
    T: Copy,
{
    pub fn new() -> Self {
        BTree { root: None }
    }
}

pub struct Node<T>
where
    T: Eq,
    T: PartialEq,
    T: Ord,
    T: PartialOrd
{
    keys: Vec::<T>, // vector of keys
    t: i32, // minimum degree
    children: Vec::<Rc<RefCell<Node<T>>>>, // array of references to children
    leaf: bool, // whether is leaf or node
    n: i32 // number of nodes
}

// impl<T> Node<T>
// where
//     T: Eq,
//     T: Ord,
//     T: PartialEq,
//     T: PartialOrd
// {
//     pub fn new(value: T) -> Self {
//         Node {
//             parent: None,
//             left_child: None,
//             right_child: None,
//             value: value,
//         }
//     }

//     pub fn is_left_child(&self, reference_node: Rc<RefCell<Node<T>>>) -> bool {
//         if let Some(left) = self.left_child.clone() {
//             Rc::ptr_eq(&left, &reference_node)
//         } else if let Some(right) = self.right_child.clone() {
//             Rc::ptr_eq(&right, &reference_node)
//         } else {
//             false
//         }
//     }
// }