use std::{cmp::Ordering, collections::BinaryHeap};

// Definition for singly-linked list.
#[derive(PartialEq, Eq, Clone, Debug)]
pub struct ListNode {
    pub val: i32,
    pub next: Option<Box<ListNode>>,
}

impl ListNode {
    #[inline]
    fn new(val: i32) -> Self {
        ListNode { next: None, val }
    }

    pub fn insert(&self, val: i32) {}
}

impl PartialOrd<ListNode> for ListNode {
    fn partial_cmp(&self, other: &ListNode) -> Option<Ordering> {
        other.val.partial_cmp(&self.val)
    }
}

impl Ord for ListNode {
    fn cmp(&self, other: &Self) -> Ordering {
        other.val.cmp(&self.val)
    }
}

struct Solution;

impl Solution {
    pub fn merge_k_lists(lists: Vec<Option<Box<ListNode>>>) -> Option<Box<ListNode>> {
        let mut bh: BinaryHeap<Box<ListNode>> = BinaryHeap::with_capacity(lists.len());

        for list in lists {
            match list {
                Some(node) => bh.push(node),
                None => {}
            }
        }
        let mut result = Box::new(ListNode::new(i32::MIN));

        let mut curr = &mut result;

        while let Some(node) = bh.pop() {
            let new_node = Some(Box::new(ListNode::new(curr.val)));
            curr.next = new_node;
            curr = curr.next.as_mut().unwrap();

            let next = node.next;
            match next {
                Some(next_node) => bh.push(next_node),
                None => {}
            }
        }

        Some(result)
    }
}

fn main() {
    let mut bh = BinaryHeap::new();

    bh.push(1);
    bh.push(4);
    bh.push(6);
    bh.push(9);
    bh.push(10);
    bh.push(32);

    bh.push(40);
    bh.push(20);
    bh.push(15);

    println!("{}", bh.pop().unwrap_or(0));
    println!("{}", bh.pop().unwrap_or(0));
    println!("{}", bh.pop().unwrap_or(0));

    // for item in bh.iter() {
    //     println!("{}", item);
    // }
}
