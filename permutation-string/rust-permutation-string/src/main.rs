fn permutate_alternative<T: Clone>(items: &mut [T], size: usize, result: &mut Vec<Vec<T>>) {
    if size == 1 {
        result.push(items.to_vec());
        return;
    }

    for i in 0..size {
        permutate_alternative(items, size - 1, result);
        if size % 2 == 0 {
            items.swap(i, size - 1);
        } else {
            items.swap(0, size - 1);
        }
    }
}

fn permute<T: Clone>(items: &mut [T], index: usize, result: &mut Vec<Vec<T>>) {
    if index == items.len() {
        result.push(items.to_vec());
        return;
    }

    for i in index..items.len() {
        items.swap(index, i);

        permute(items, index + 1, result);

        //backtracking
        items.swap(index, i);
    }
}

fn permutation(str: &Vec<char>) -> Vec<String> {
    let mut permutations: Vec<Vec<char>> = Vec::new();

    permute(&mut str.clone(), 0, &mut permutations);

    permutations.sort();
    let result: Vec<String> = permutations
        .iter()
        .map(|chars| chars.iter().collect())
        .collect();
    result
}

fn main() {
    let input = vec!['A', 'B', 'C', 'D'];
    println!("{:?}", permutation(&input).len());
}

#[cfg(test)]
#[test]
fn abc() {
    let input = vec!['A', 'B', 'C'];

    assert_eq!(
        permutation(&input),
        vec!["ABC", "ACB", "BAC", "BCA", "CAB", "CBA"]
    );
}
#[test]
fn abcd() {
    let input = vec!['A', 'B', 'C', 'D'];

    assert_eq!(
        permutation(&input),
        vec![
            "ABCD", "ABDC", "ACBD", "ACDB", "ADBC", "ADCB", "BACD", "BADC", "BCAD", "BCDA", "BDAC",
            "BDCA", "CABD", "CADB", "CBAD", "CBDA", "CDAB", "CDBA", "DABC", "DACB", "DBAC", "DBCA",
            "DCAB", "DCBA"
        ]
    );
}
