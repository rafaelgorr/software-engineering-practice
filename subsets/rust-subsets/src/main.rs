struct Solution;

fn subset(
    nums: &Vec<i32>,
    n: usize,
    start: usize,
    instance: &mut Vec<i32>,
    result: &mut Vec<Vec<i32>>,
) {
    if instance.len() == n {
        result.push(instance.clone());
        return;
    }

    for i in (start + 1)..nums.len() {
        instance.push(nums[i]);
        subset(nums, n, i, instance, result);
        instance.pop();
    }
}

impl Solution {
    pub fn subsets(nums: Vec<i32>) -> Vec<Vec<i32>> {
        let mut result = vec![vec![]];

        for n in 0..=nums.len() {
            for i in 0..nums.len() {
                let mut instance = vec![];
                instance.push(nums[i]);
                subset(&nums, n, i, &mut instance, &mut result);
            }
        }
        result
    }
}

fn main() {
    println!("{:?}", Solution::subsets(vec![1, 2, 3]));
}

#[test]
fn base() {
    let mut result = Solution::subsets(vec![1, 2, 3]);
    let mut expected = vec![
        vec![],
        vec![1],
        vec![2],
        vec![1, 2],
        vec![3],
        vec![1, 3],
        vec![2, 3],
        vec![1, 2, 3],
    ];
    result.sort();
    expected.sort();
    assert_eq!(result, expected);
}
