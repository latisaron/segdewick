// I really dislike red-black trees, while they may be faster in insertion, they are overall
// far less intuitive and more verbose than the AVL, which I deeply enjoyed coding.

// use std::{
//     cell::RefCell, fmt::Display, rc::{
//         Rc,
//         Weak,
//     }
// };

// // 1. root is black
// // 2. red cant have red as child
// // 3. every path from a node to its descendants must have the same number of black nodes
// // 4. all nil nodes are black
// pub struct RedBlackTree<T>
// where
//     T: Eq,
//     T: Ord,
//     T: PartialEq,
//     T: PartialOrd
// {
//     root: Option<Rc<RefCell<Node<T>>>>
// }

// impl<T> RedBlackTree<T>
// where
//     T: Eq,
//     T: PartialEq,
//     T: Ord,
//     T: PartialOrd,
//     T: Copy,
// {
//     pub fn new() -> Self {
//         RedBlackTree { root: None }
//     }

//     pub fn insert(&mut self, value: T) {
//         let mut new_node = Node::new(value);
//         if let Some(mut current_node) = self.root.clone() {
//             loop {
//                 let geq = current_node.borrow().value >= value;
//                 if geq {
//                     let has_left_child = current_node.borrow().left_child.is_some();
//                     if has_left_child {
//                         let left = current_node.borrow().left_child.clone().unwrap();
//                         current_node = left;
//                     } else {
//                         new_node.parent = Some(Rc::downgrade(&current_node));
//                         let reference = Rc::new(RefCell::new(new_node));
//                         current_node.borrow_mut().left_child = Some(reference.clone());
//                         current_node = reference.clone();
//                         break;
//                     }
//                 } else {
//                     let has_right_child = current_node.borrow().right_child.is_some();
//                     if has_right_child {
//                         let right = current_node.borrow().right_child.clone().unwrap();
//                         current_node = right;
//                     } else {
//                         new_node.parent = Some(Rc::downgrade(&current_node));
//                         let reference = Rc::new(RefCell::new(new_node));
//                         current_node.borrow_mut().right_child = Some(reference.clone());
//                         current_node = reference.clone();
//                         break;
//                     }
//                 }
//             }

//             let mut is_parent_red = current_node.borrow().parent.clone().unwrap().upgrade().unwrap().borrow().is_red();

//             while is_parent_red {
//                 let parent = current_node.borrow().parent.clone().unwrap().upgrade().unwrap();
//                 let has_grandparent = parent.borrow().parent.is_some();
//                 if has_grandparent {
//                     let upgraded_grandparent = parent.borrow().parent.clone().unwrap().upgrade().unwrap();
//                     let is_left_child_of_grandparent = upgraded_grandparent.borrow().is_left_child(current_node.clone())
//                     if  is_left_child_of_grandparent {
//                         if let Some(mut uncle) = upgraded_grandparent.borrow().right_child.clone() {
//                             let is_uncle_red = uncle.borrow().is_red();

//                             // case 1, in which uncle is red
//                             if is_uncle_red {
//                                 uncle.borrow_mut().red = false;
//                                 upgraded_grandparent.borrow_mut().red = false;
//                                 current_node = upgraded_grandparent.clone();
//                             } else if !parent.borrow().is_left_child(current_node) {
//                                 current_node = parent.clone();

//                             }
//                         }
//                     } else {
//                         if let Some(uncle) = upgraded_grandparent.borrow().left_child.clone() {
                            
//                         }
//                     }
//                 }

//                 is_parent_red = current_node.borrow().parent.clone().unwrap().upgrade().unwrap().borrow().is_red();
//             }

//             self.root.clone().unwrap().borrow_mut().red = false;
//         } else {
//             new_node.red = false;
//             self.root = Some(Rc::new(RefCell::new(new_node)));
//         }
//     }
// }

// pub struct Node<T>
// where
//     T: Eq,
//     T: PartialEq,
//     T: Ord,
//     T: PartialOrd
// {
//     parent: Option<Weak<RefCell<Node<T>>>>,
//     left_child: Option<Rc<RefCell<Node<T>>>>,
//     right_child: Option<Rc<RefCell<Node<T>>>>,
//     red: bool, // false is black, red is red
//     value: T
// }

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
//             red: true,
//         }
//     }

//     pub fn is_red(&self) -> bool {
//         self.red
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