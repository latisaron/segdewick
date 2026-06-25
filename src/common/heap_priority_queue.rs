use std::{collections::VecDeque, fmt::Debug, thread::current};

pub struct HeapPriorityQueue<T>
where
T: Ord,
T: PartialOrd,
T: Eq,
T: PartialEq,
{
    pub ary: VecDeque<T>,
}

impl<T> HeapPriorityQueue<T>
where
T: Ord,
T: PartialOrd,
T: Eq,
T: PartialEq,
T: Debug
{
    pub fn new() -> Self {
        let ary = VecDeque::<T>::new();
        HeapPriorityQueue { ary }
    }

    pub fn insert(&mut self, item: T) {
        let mut current_index =  self.ary.len();
        self.ary.push_back(item);

        loop {
            if current_index <= 0 {
                break;
            }
            if self.ary[current_index] > self.ary[(current_index - 1) / 2] {
                self.ary.swap(current_index, (current_index - 1) / 2);
                current_index = (current_index - 1) / 2;
            } else {
                break;
            }
        }
    }

    pub fn pop(&mut self) -> Option<T> {
        if self.ary.len() > 0 {
            let max = self.ary.pop_front();
            let mut current_index = 0;

            let mut left_bigger = true;
            let mut right_bigger = true;
            while left_bigger || right_bigger {
                left_bigger = false;
                right_bigger = false;

                let left_child_index = current_index * 2 + 1;
                let right_child_index = current_index * 2 + 2;
                if left_child_index < self.ary.len() {
                    if self.ary[left_child_index] > self.ary[current_index] {
                        left_bigger = true;
                    }
                }
                
                if right_child_index < self.ary.len() {
                    if self.ary[right_child_index] > self.ary[current_index] {
                        right_bigger = true;
                    }
                }

                if right_bigger && left_bigger {
                    if self.ary[right_child_index] > self.ary[left_child_index] {
                        left_bigger = false;
                    } else {
                        right_bigger = false;
                    }
                }

                if right_bigger {
                    self.ary.swap(right_child_index, current_index);
                    current_index = right_child_index;
                } else if left_bigger {
                    self.ary.swap(left_child_index, current_index);
                    current_index = left_child_index;
                } else {
                    break;
                }
            }
            return max;
        } else {
            None
        }
    }
}

#[test]
pub fn test_insert() {
    let mut hpq = HeapPriorityQueue::new();
    hpq.insert(3);
    hpq.insert(2);
    hpq.insert(5);
    hpq.insert(9);
    hpq.insert(4);
    hpq.insert(3);
    hpq.insert(2);
    hpq.insert(10);

    println!("ary is {:?}", hpq.ary);

    println!("pop is {:?}", hpq.pop());
    println!("pop is {:?}", hpq.pop());
    println!("pop is {:?}", hpq.pop());
    println!("pop is {:?}", hpq.pop());
    println!("pop is {:?}", hpq.pop());
    println!("pop is {:?}", hpq.pop());
    println!("pop is {:?}", hpq.pop());
    println!("pop is {:?}", hpq.pop());
    println!("pop is {:?}", hpq.pop());
    println!("pop is {:?}", hpq.pop());
    println!("pop is {:?}", hpq.pop());
}
