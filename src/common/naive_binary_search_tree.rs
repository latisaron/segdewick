use std::cell::RefCell;
use std::rc::{Rc, Weak};
pub struct NaiveBinarySearchTree {
    root: Option<Rc<RefCell<Node>>>,
}

pub struct Node {
    pub right_child: Option<Rc<RefCell<Node>>>,
    pub left_child: Option<Rc<RefCell<Node>>>,
    pub parent: Option<Weak<RefCell<Node>>>,
    pub value: i32,
}

impl Node {
    pub fn new(value: i32, parent: Option<Weak<RefCell<Node>>>) -> Self {
        Node {
            right_child: None,
            left_child: None,
            parent,
            value,
        }
    }

    pub fn traverse_one(&self, buf: &mut Vec<i32>) {
        buf.push(self.value);
        if let Some(left_node) = self.left_child.clone() {
            left_node.borrow().traverse_one(buf);
        }
        if let Some(right_node) = self.right_child.clone() {
            right_node.borrow().traverse_one(buf);
        }
    }

    pub fn traverse_two(&self, buf: &mut Vec<i32>) {
        if let Some(left_node) = self.left_child.clone() {
            left_node.borrow().traverse_two(buf);
        }
        buf.push(self.value);
        if let Some(right_node) = self.right_child.clone() {
            right_node.borrow().traverse_two(buf);
        }
    }

    pub fn traverse_three(&self, buf: &mut Vec<i32>) {
        if let Some(left_node) = self.left_child.clone() {
            left_node.borrow().traverse_three(buf);
        }
        if let Some(right_node) = self.right_child.clone() {
            right_node.borrow().traverse_three(buf);
        }
        buf.push(self.value);
    }

    pub fn find_item(&self, value: i32) -> bool {
        if self.value == value {
            return true
        } else if value >= self.value {
            if let Some(right_node) = self.right_child.clone() {
                return right_node.borrow().find_item(value);
            }
        } else {
            if let Some(left_node) = self.left_child.clone() {
                return left_node.borrow().find_item(value);
            }
        }
        false
    }
}

impl NaiveBinarySearchTree {
    pub fn new() -> Self {
        NaiveBinarySearchTree { root: None }
    }

    pub fn insert(&mut self, value: i32) {
        if let Some(mut current_node) = self.root.clone() {
            loop {
                if current_node.borrow().value >= value {
                    if current_node.borrow().left_child.is_some() {
                        let next = current_node.borrow().left_child.as_ref().unwrap().clone();
                        current_node = next;
                    } else {
                        let new_node = Node::new(
                            value,
                            Some(Rc::downgrade(&current_node)),
                        );
                        current_node.borrow_mut().left_child = Some(Rc::new(RefCell::new(new_node)));
                        return;
                    }
                } else {
                    if current_node.borrow().right_child.is_some() {
                        let next = current_node.borrow().right_child.as_ref().unwrap().clone();
                        current_node = next;
                    } else {
                        let new_node = Node::new(
                            value,
                            Some(Rc::downgrade(&current_node)),
                        );
                        current_node.borrow_mut().right_child = Some(Rc::new(RefCell::new(new_node)));
                        return;
                    }
                }
            }
        } else {
            let new_root = Node::new(
                value,
                None,
            );
            self.root = Some(Rc::new(RefCell::new(new_root)));
        }
    }

    pub fn traverse_one(&self) -> Vec<i32> {
        let mut ary = Vec::<i32>::new();
        if let Some(current_node) = self.root.clone() {
            current_node.borrow().traverse_one(&mut ary);
        }
        return ary;
    }

    pub fn traverse_two(&self) -> Vec<i32> {
        let mut ary = Vec::<i32>::new();
        if let Some(current_node) = self.root.clone() {
            current_node.borrow().traverse_two(&mut ary);
        }
        return ary;
    }

    pub fn traverse_three(&self) -> Vec<i32> {
        let mut ary = Vec::<i32>::new();
        if let Some(current_node) = self.root.clone() {
            current_node.borrow().traverse_three(&mut ary);
        }
        return ary;
    }

    pub fn find_item(&self, value: i32) -> bool {
        if let Some(current_node) = self.root.clone() {
            return current_node.borrow().find_item(value);
        }
        false
    }
}

fn create_tree() -> NaiveBinarySearchTree {
    let ary = [5, 3, 8, 2, 1, 6, 7, 9];
    let mut nbst = NaiveBinarySearchTree::new();
    for item in ary {
        nbst.insert(item);
    }
    return nbst;
}

#[test]
pub fn traverse_one_test() {
    let nbst = create_tree();
    let ary = nbst.traverse_one();
    let ref_ary = [5, 3, 2, 1, 8, 6, 7, 9];
    for index in 0..ary.len() {
        assert!(ary[index] == ref_ary[index]);
    }

}

#[test]
pub fn traverse_two_test() {
    let nbst = create_tree();
    let ary = nbst.traverse_two();
    let ref_ary =  [1, 2, 3, 5, 6, 7, 8, 9];
    for index in 0..ary.len() {
        assert!(ary[index] == ref_ary[index]);
    }
}

#[test]
pub fn traverse_three_test() {
    let nbst = create_tree();
    let ary = nbst.traverse_three();
    let ref_ary =  [1, 2, 3, 7, 6, 9, 8, 5];
    for index in 0..ary.len() {
        assert!(ary[index] == ref_ary[index]);
    }
}
#[test]
pub fn find_item_true() {
    let nbst = create_tree();
    assert!(nbst.find_item(5));
}

#[test]
pub fn find_item_false() {
    let nbst = create_tree();
    assert!(!nbst.find_item(1337));
}
