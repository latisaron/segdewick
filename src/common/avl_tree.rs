use std::{
    cell::RefCell, fmt::Display, rc::{
        Rc,
        Weak,
    }
};



pub struct AVLTree<T>
where
    T: PartialEq,
    T: PartialOrd,
    T: Copy,
{
    root: Option<Rc<RefCell<Node<T>>>>,   
}

impl<T> AVLTree<T>
where 
    T: PartialEq,
    T: PartialOrd,
    T: Copy,
    T: Display
{
    pub fn new() -> Self {
        AVLTree { root: None }
    }

    fn compute_rating(node: &Rc<RefCell<Node<T>>>) -> i32 {
        let left_height = Self::height(&node.borrow().left_child);
        let right_height = Self::height(&node.borrow().right_child);
        left_height - right_height
    }

    fn height(node: &Option<Rc<RefCell<Node<T>>>>) -> i32 {
        match node {
            None => 0,
            Some(n) => 1 + Self::height(&n.borrow().left_child)
                            .max(Self::height(&n.borrow().right_child))
        }
    }

    fn left_left_rotation(&mut self, current: Rc<RefCell<Node<T>>>) {
        let left_child = current.borrow().left_child.clone().unwrap();
        
        if Rc::ptr_eq(&self.root.clone().unwrap(), &current) {
            self.root = Some(left_child.clone());
        }

        let middle = left_child.borrow().right_child.clone();
        
        let has_grandparent = current.borrow().parent.is_some();

        if has_grandparent {
            let upgraded_grandparent = {
                current.borrow().parent.clone().unwrap().upgrade().unwrap()
            };

            let is_left = upgraded_grandparent.borrow().child_direction(&current);
            if is_left {
                upgraded_grandparent.borrow_mut().left_child = Some(left_child.clone());
            } else {
                upgraded_grandparent.borrow_mut().right_child = Some(left_child.clone());
            }
            left_child.borrow_mut().parent = Some(Rc::downgrade(&upgraded_grandparent.clone()));
        } else {
            left_child.borrow_mut().parent = None;
        }

        current.borrow_mut().parent = Some(Rc::downgrade(&left_child.clone()));
        if let Some(middle_node) = middle {
            middle_node.borrow_mut().parent = Some(Rc::downgrade(&current.clone()));
            current.borrow_mut().left_child = Some(middle_node.clone());
        } else {
            current.borrow_mut().left_child = None; 
        }
    
        left_child.borrow_mut().right_child = Some(current.clone());
        
        let new_current_rating = Self::compute_rating(&current);
        current.borrow_mut().rating = new_current_rating;
        let new_left_rating = Self::compute_rating(&left_child);
        left_child.borrow_mut().rating = new_left_rating;

    }

    fn right_right_rotation(&mut self, current: Rc<RefCell<Node<T>>>) {
        let right_child = current.borrow().right_child.clone().unwrap();
        let middle = right_child.borrow().left_child.clone();
        if Rc::ptr_eq(&self.root.clone().unwrap(), &current) {
            self.root = Some(right_child.clone());
        }

        let has_grandparent = current.borrow().parent.is_some();

        if has_grandparent {
            let upgraded_grandparent = current.borrow().parent.clone().unwrap().upgrade().unwrap();

            let is_left = upgraded_grandparent.borrow().child_direction(&current);
            
            if is_left {
                upgraded_grandparent.borrow_mut().left_child = Some(right_child.clone());
            } else {
                upgraded_grandparent.borrow_mut().right_child = Some(right_child.clone());
            }

            right_child.borrow_mut().parent = Some(Rc::downgrade(&upgraded_grandparent.clone()));
        } else {
            right_child.borrow_mut().parent = None;
        }

        right_child.borrow_mut().left_child = Some(current.clone());
        if let Some(middle_node) = middle {
            current.borrow_mut().right_child = Some(middle_node.clone());
            middle_node.borrow_mut().parent = Some(Rc::downgrade(&current.clone()));
        } else {
            current.borrow_mut().right_child = None;
        }

        current.borrow_mut().parent = Some(Rc::downgrade(&right_child));

        let new_current_rating = Self::compute_rating(&current);
        current.borrow_mut().rating = new_current_rating;
        let new_right_rating = Self::compute_rating(&right_child);
        right_child.borrow_mut().rating = new_right_rating;
    }

    pub fn left_right_rotation(&mut self, current: Rc<RefCell<Node<T>>>) {
        let mut left_child = current.borrow().left_child.clone().unwrap();
        self.right_right_rotation(left_child);
        self.left_left_rotation(current);
    }

    pub fn right_left_rotation(&mut self, current: Rc<RefCell<Node<T>>>) {
        let mut right_child = current.borrow().right_child.clone().unwrap();
        self.left_left_rotation(right_child);
        self.right_right_rotation(current);
    }

    pub fn insert(&mut self, value: T) {
        let mut flag = 0;
        if let Some(mut current_node) = self.root.clone() {
            loop {
                if current_node.borrow().value >= value {
                    if current_node.borrow().left_child.is_some() {
                        let next = current_node.borrow().left_child.as_ref().unwrap().clone();
                        current_node = next;
                    } else {
                        let mut new_node = Node::new(value);
                        new_node.parent = Some(Rc::downgrade(&current_node));
                        current_node.borrow_mut().left_child = Some(Rc::new(RefCell::new(new_node)));
                        flag = 1;
                        break;
                    };
                } else {
                    if current_node.borrow().right_child.is_some() {
                        let next = current_node.borrow().right_child.as_ref().unwrap().clone();
                        current_node = next;
                    } else {
                        let mut new_node = Node::new(value);
                        new_node.parent = Some(Rc::downgrade(&current_node));
                        current_node.borrow_mut().right_child = Some(Rc::new(RefCell::new(new_node)));
                        flag = -1;
                        break;
                    };
                }
            }

            loop {
                let (rating, has_parent) = {
                    let mut node = current_node.borrow_mut();
                    node.rating += flag;
                
                    (node.rating, node.parent.is_some())
                };
                
                if rating == 0 {
                    break;
                }

                if rating == 2 {
                    let left_child_rating = current_node.borrow().left_child.clone().unwrap().borrow().rating;
                    if left_child_rating == 1 {
                        self.left_left_rotation(current_node.clone());
                    } else {
                        self.left_right_rotation(current_node.clone());
                    }
                    break;
                } else if rating == -2 {
                    let right_child_rating = current_node.borrow().right_child.clone().unwrap().borrow().rating;
                    if right_child_rating == -1 {
                        self.right_right_rotation(current_node.clone());
                    } else {
                        self.right_left_rotation(current_node.clone());
                    }
                    break;
                }

                if has_parent {
                    let parent = current_node.borrow().parent.clone().unwrap().upgrade().unwrap();

                    if let Some(left_child) = parent.borrow().left_child.clone() {
                        if Rc::ptr_eq(&current_node, &left_child) {
                            flag = 1;
                        } else {
                            flag = -1;
                        }
                    } else {
                        flag = -1;
                    }
                }

                if !has_parent {
                    break;
                }

                let parent = current_node.borrow().parent.clone().unwrap().upgrade().unwrap();
                current_node = parent;
            }
        } else {
            let new_node = Node::new(value);
            self.root = Some(Rc::new(RefCell::new(new_node)));
        }
    }
}

pub struct Node<T> where T: PartialEq, T: PartialOrd {
    pub right_child: Option<Rc<RefCell<Node<T>>>>,
    pub left_child: Option<Rc<RefCell<Node<T>>>>,
    pub parent: Option<Weak<RefCell<Node<T>>>>,
    rating: i32,
    value: T,
}

impl<T> Node<T> where T: PartialEq, T: PartialOrd {
    fn new(value: T) -> Self {
        Node {
            right_child: None,
            left_child: None,
            parent: None,
            rating: 0,
            value,
        }
    }

    fn child_direction(&self, child: &Rc<RefCell<Node<T>>>) -> bool {
        // true is left
        // false is right
        if let Some(left_child) = self.left_child.clone() {
            return Rc::ptr_eq(&left_child, child);
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn print_tree(node: &Option<Rc<RefCell<Node<i32>>>>, depth: usize) {
        match node {
            None => {},
            Some(n) => {
                let right = n.borrow().right_child.clone();
                let left = n.borrow().left_child.clone();
                let val = n.borrow().value;
                let rating = n.borrow().rating;
                println!("{}{} (rating: {})", "  ".repeat(depth), val, rating);
                print_tree(&left, depth + 1);
                print_tree(&right, depth + 1);
            }
        }
    }


    fn inorder(node: &Option<Rc<RefCell<Node<i32>>>>) -> Vec<i32> {
        match node {
            None => vec![],
            Some(n) => {
                let mut result = vec![];
                let left = n.borrow().left_child.clone();
                let right = n.borrow().right_child.clone();
                result.extend(inorder(&left));
                result.push(n.borrow().value);
                result.extend(inorder(&right));
                result
            }
        }
    }

    fn is_balanced(node: &Option<Rc<RefCell<Node<i32>>>>) -> bool {
        match node {
            None => true,
            Some(n) => {
                let left = n.borrow().left_child.clone();
                let right = n.borrow().right_child.clone();
                let left_h = AVLTree::<i32>::height(&left);
                let right_h = AVLTree::<i32>::height(&right);
                (left_h - right_h).abs() <= 1
                    && is_balanced(&left)
                    && is_balanced(&right)
            }
        }
    }

    // triggers LL rotation: insert 3, 2, 1
    #[test]
    fn test_left_left() {
        let mut tree = AVLTree::new();
        tree.insert(3);
        tree.insert(2);
        tree.insert(1);
        assert_eq!(inorder(&tree.root), vec![1, 2, 3]);
        assert!(is_balanced(&tree.root));
        assert_eq!(tree.root.as_ref().unwrap().borrow().value, 2);
    }

    // triggers RR rotation: insert 1, 2, 3
    #[test]
    fn test_right_right() {
        let mut tree = AVLTree::new();
        tree.insert(1);
        tree.insert(2);
        tree.insert(3);
        print_tree(&tree.root, 0);
        assert_eq!(inorder(&tree.root), vec![1, 2, 3]);
        assert!(is_balanced(&tree.root));
        assert_eq!(tree.root.as_ref().unwrap().borrow().value, 2);
    }

    // triggers LR rotation: insert 3, 1, 2
    #[test]
    fn test_left_right() {
        let mut tree = AVLTree::new();
        tree.insert(3);
        tree.insert(1);
        tree.insert(2);
        assert_eq!(inorder(&tree.root), vec![1, 2, 3]);
        assert!(is_balanced(&tree.root));
        assert_eq!(tree.root.as_ref().unwrap().borrow().value, 2);
    }

    // triggers RL rotation: insert 1, 3, 2
    #[test]
    fn test_right_left() {
        let mut tree = AVLTree::new();
        tree.insert(1);
        tree.insert(3);
        tree.insert(2);
        assert_eq!(inorder(&tree.root), vec![1, 2, 3]);
        assert!(is_balanced(&tree.root));
        assert_eq!(tree.root.as_ref().unwrap().borrow().value, 2);
    }

    // many inserts, check ordering and balance hold throughout
    #[test]
    fn test_large_sequential() {
        let mut tree = AVLTree::new();
        for i in 1..=20 {
            tree.insert(i);
            assert!(is_balanced(&tree.root), "unbalanced after inserting {}", i);
        }
        assert_eq!(inorder(&tree.root), (1..=20).collect::<Vec<_>>());
    }

    #[test]
    fn test_large_reverse() {
        let mut tree = AVLTree::new();
        for i in (1..=20).rev() {
            tree.insert(i);
            assert!(is_balanced(&tree.root), "unbalanced after inserting {}", i);
        }
        assert_eq!(inorder(&tree.root), (1..=20).collect::<Vec<_>>());
    }

    #[test]
    fn test_duplicates() {
        let mut tree = AVLTree::new();
        tree.insert(1);
        tree.insert(1);
        tree.insert(1);
        assert!(is_balanced(&tree.root));
        assert_eq!(inorder(&tree.root), vec![1, 1, 1]);
    }
}