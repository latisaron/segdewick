// this one is the implementation with rc and refcell
// you can find box / arena / unsafe below

use std::{cell::{Ref, RefCell}, fmt::{Alignment::Right, Debug}, rc::{Rc, Weak}};

pub struct Node<T>
where
    T: Ord,
    T: PartialOrd,
    T: Eq,
    T: PartialEq,
    T: Debug,
{
    values: Vec<T>,
    children: Vec<Rc<RefCell<Node<T>>>>,
    parent: Option<Weak<RefCell<Node<T>>>>,
}

impl<T> Node<T>
where
    T: Ord,
    T: PartialOrd,
    T: Eq,
    T: PartialEq,
    T: Debug,
{
    pub fn new(value: Vec<T>) -> Self {
        Self {
            values: value,
            children: vec![],
            parent: None,
        }
    }

    pub fn new_value_position(&self, value: &T) -> usize {
        for index in 0..self.values.len() {
            if self.values[index] > *value {
                return index;
            }
        }
        return self.values.len();
    }

    pub fn child_position(&self, node: &Rc<RefCell<Node<T>>>) -> usize {
        let nchildren = self.children.len();
        for i in 0..nchildren {
            if Rc::ptr_eq(&self.children[i], node) {
                return i;
            }
        }
        return 0;
    }
}

pub struct BTree<T>
where
    T: Ord,
    T: PartialOrd,
    T: Eq,
    T: PartialEq,
    T: Debug,
{
    root: Option<Rc<RefCell<Node<T>>>>,
    k: usize,
}

impl<T> BTree<T>
where
    T: Ord,
    T: PartialOrd,
    T: Eq,
    T: PartialEq,
    T: Debug,
{
    pub fn new(k: usize) -> Self {
        Self {
            root: None,
            k,
        }
    }

    pub fn insert(&mut self, value: T) {
        let has_root = self.root.is_some();

        if has_root {
            let mut current_node = self.root.clone().unwrap();
            loop {
                let has_children = current_node.borrow().children.len() != 0;

                let position = current_node.borrow().new_value_position(&value);
                if has_children {
                    let child_node = current_node.borrow().children[position].clone();
                    current_node = child_node;
                } else {
                    current_node.borrow_mut().values.insert(position, value);
                    self.bubble_split(current_node.clone());
                    break;
                }
            }
        } else {
            self.root = Some(Rc::new(RefCell::new(Node::new(vec![value]))));
        }
    }

    fn is_node_full(&mut self, node: &Rc<RefCell<Node<T>>>) -> bool {
        ( 2 * self.k - 1) == node.borrow().values.len()
    }

    fn bubble_split(&mut self, node: Rc<RefCell<Node<T>>>) {
        let is_node_full = self.is_node_full(&node);
        let position = node.borrow().values.len() / 2;
        if is_node_full {
            let has_parent = node.borrow().parent.is_some();
            if has_parent {
                let parent_reference = node.borrow().parent.clone().unwrap().upgrade().unwrap();

                let mut left_values = vec![];
                let mut right_values = vec![];

                let mut new_vec = vec![];
                std::mem::swap(&mut node.borrow_mut().values, &mut new_vec);
                
                for _ in 0..position {
                    left_values.push(new_vec.remove(0));
                }
                let value = new_vec.remove(0);
                while !new_vec.is_empty() {
                    right_values.push(new_vec.remove(0));
                }

                let mut new_vec = vec![];
                std::mem::swap(&mut new_vec, &mut node.borrow_mut().children);
                let (left_children, right_children) = if new_vec.is_empty() {
                    (vec![], vec![])
                } else {
                    let right = new_vec.split_off(position + 1);
                    (new_vec, right)
                };

                let mut left_node = Node::new(left_values);
                left_node.children = left_children;
                left_node.parent = Some(Rc::downgrade(&parent_reference.clone()));
                let left_node_reference = Rc::new(RefCell::new(left_node));
                for node in left_node_reference.borrow_mut().children.iter_mut() {
                    node.borrow_mut().parent = Some(Rc::downgrade(&left_node_reference.clone()));
                }

                let mut right_node = Node::new(right_values);
                right_node.children = right_children;
                right_node.parent = Some(Rc::downgrade(&parent_reference.clone()));
                let right_node_reference = Rc::new(RefCell::new(right_node));
                for node in right_node_reference.borrow_mut().children.iter_mut() {
                    node.borrow_mut().parent = Some(Rc::downgrade(&right_node_reference.clone()));
                }
                

                let new_position = parent_reference.borrow().new_value_position(&value);
                parent_reference.borrow_mut().children.insert(new_position, left_node_reference.clone());
                parent_reference.borrow_mut().children.insert(new_position + 1, right_node_reference.clone());
                parent_reference.borrow_mut().values.insert(new_position, value);
                
                let node_to_be_deleted_pos = parent_reference.borrow().child_position(&node);
                parent_reference.borrow_mut().children.remove(node_to_be_deleted_pos);

                self.bubble_split(parent_reference);
            } else {
                let mut new_vec = vec![];
                std::mem::swap(&mut node.borrow_mut().values, &mut new_vec);
                
                let mut left_values = vec![];
                let mut right_values = vec![];

                for _ in 0..position {
                    left_values.push(new_vec.remove(0));
                }
                let value = new_vec.remove(0);
                while !new_vec.is_empty() {
                    right_values.push(new_vec.remove(0));
                }

                let mut new_vec = vec![];
                std::mem::swap(&mut new_vec, &mut node.borrow_mut().children);
                let (left_children, right_children) = if new_vec.is_empty() {
                    (vec![], vec![])
                } else {
                    let right = new_vec.split_off(position + 1);
                    (new_vec, right)
                };

                let new_node = Node::new(vec![value]);
                let mut left_node = Node::new(left_values);

                left_node.children = left_children;
                let left_node_reference = Rc::new(RefCell::new(left_node));
                for node in left_node_reference.borrow_mut().children.iter_mut() {
                    node.borrow_mut().parent = Some(Rc::downgrade(&left_node_reference.clone()));
                }

                let mut right_node = Node::new(right_values);
                right_node.children = right_children;
                let right_node_reference = Rc::new(RefCell::new(right_node));
                for node in right_node_reference.borrow_mut().children.iter_mut() {
                    node.borrow_mut().parent = Some(Rc::downgrade(&right_node_reference.clone()));
                }

                self.root = Some(Rc::new(RefCell::new(new_node)));

                self.root.clone().unwrap().borrow_mut().children.push(left_node_reference.clone());
                self.root.clone().unwrap().borrow_mut().children.push(right_node_reference.clone());

                let root_reference = self.root.clone().unwrap();
                root_reference.borrow_mut().children[0].borrow_mut().parent = Some(Rc::downgrade(&root_reference.clone()));
                root_reference.borrow_mut().children[1].borrow_mut().parent = Some(Rc::downgrade(&root_reference.clone()));
                
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn collect_values(node: &Rc<RefCell<Node<i32>>>) -> Vec<i32> {
        node.borrow().values.clone()
    }

    // inserts values and checks the root looks right
    #[test]
    fn test_single_insert() {
        let mut tree = BTree::new(2);
        tree.insert(1);
        let root = tree.root.unwrap();
        assert_eq!(collect_values(&root), vec![1]);
    }

    #[test]
    fn test_two_inserts_no_split() {
        let mut tree = BTree::new(2);
        tree.insert(1);
        tree.insert(2);
        let root = tree.root.unwrap();
        assert_eq!(collect_values(&root), vec![1, 2]);
    }

    // k=2 means full at 3 values, so inserting 3 should trigger a split
    #[test]
    fn test_split_creates_new_root() {
        let mut tree = BTree::new(2);
        tree.insert(1);
        tree.insert(2);
        tree.insert(3);
        let root = tree.root.unwrap();
        assert_eq!(collect_values(&root), vec![2]);
        assert_eq!(root.borrow().children.len(), 2);
        assert_eq!(collect_values(&root.borrow().children[0]), vec![1]);
        assert_eq!(collect_values(&root.borrow().children[1]), vec![3]);
    }

    #[test]
    fn test_insert_into_existing_leaf() {
        let mut tree = BTree::new(2);
        tree.insert(1);
        tree.insert(3);
        tree.insert(2); // goes into root which already has [1,3], triggers split
        let root = tree.root.unwrap();
        assert_eq!(collect_values(&root), vec![2]);
    }

    #[test]
    fn test_larger_sequence() {
        let mut tree = BTree::new(2);
        for i in [5, 3, 7, 1, 4, 6, 8] {
            tree.insert(i);
        }
        // tree should still be valid — root exists and has children
        let root = tree.root.unwrap();
        assert!(!root.borrow().values.is_empty());
    }

    // check parent pointers are set correctly after a split
    #[test]
    fn test_parent_pointers_after_split() {
        let mut tree = BTree::new(2);
        tree.insert(1);
        tree.insert(2);
        tree.insert(3);
        let root = tree.root.unwrap();
        for child in root.borrow().children.iter() {
            let parent = child.borrow().parent.clone().unwrap().upgrade().unwrap();
            assert!(Rc::ptr_eq(&parent, &root));
        }
    }

    // inserting sorted sequence stresses right-spine splits
    #[test]
    fn test_sorted_inserts() {
        let mut tree = BTree::new(2);
        for i in 0..10 {
            tree.insert(i);
        }
        assert!(tree.root.is_some());
    }

    // inserting reverse sorted stresses left-spine splits
    #[test]
    fn test_reverse_sorted_inserts() {
        let mut tree = BTree::new(2);
        for i in (0..10).rev() {
            tree.insert(i);
        }
        assert!(tree.root.is_some());
    }

    #[test]
    fn test_children_count_after_split() {
        let mut tree = BTree::new(2);
        tree.insert(1);
        tree.insert(2);
        tree.insert(3);
        let root = tree.root.unwrap();
        // root should have exactly 2 children after one split
        assert_eq!(root.borrow().children.len(), 2);
    }
}

#[test]
fn test_k3_parent_pointers_after_split() {
    let mut tree = BTree::new(3);
    for i in [1, 2, 3, 4, 5, 6] {
        tree.insert(i);
    }
    let root = tree.root.unwrap();
    for child in root.borrow().children.iter() {
        let parent = child.borrow().parent.clone().unwrap().upgrade().unwrap();
        assert!(Rc::ptr_eq(&parent, &root));
    }
}

#[test]
fn test_k3_sorted_inserts() {
    let mut tree = BTree::new(3);
    for i in 0..20 {
        tree.insert(i);
    }
    assert!(tree.root.is_some());
}