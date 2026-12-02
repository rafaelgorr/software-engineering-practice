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

fn permutation(str: &Vec<char>) {
    let mut permutations: Vec<Vec<char>> = Vec::new();

    permute(&mut str.clone(), 0, &mut permutations);

    let result: Vec<String> = permutations
        .iter()
        .map(|chars| chars.iter().collect())
        .collect();
    // permutations.sort();
    println!("{:?}", result);
}

fn main() {
    let input = vec!['A', 'B', 'C'];
    permutation(&input);
}
