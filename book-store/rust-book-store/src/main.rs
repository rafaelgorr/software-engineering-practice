mod basket_builder;
use std::collections::{HashMap, HashSet};

use basket_builder::BasketBuilder;

#[derive(Hash, Clone, Ord, PartialOrd, Eq, PartialEq, Debug)]
enum Book {
    First,
    Second,
    Third,
    Fourth,
    Fifth,
}

fn basket_cost(basket: &Vec<Book>) -> i32 {
    let discount = match basket.len() {
        0 => 0.0,
        1 => 1.0,
        2 => 0.95,
        3 => 0.9,
        4 => 0.8,
        5 => 0.75,
        _ => 0.0,
    };

    let len_f64 = basket.len() as f64;
    (len_f64 * 8.0 * discount * 100.0) as i32
}

type State = (Vec<Book>, Vec<Vec<Book>>);

fn find_min_basket(
    books: Vec<Book>,
    baskets: Vec<Vec<Book>>,
    dp: &mut HashMap<State, Vec<Vec<Book>>>,
) -> Vec<Vec<Book>> {
    if books.len() == 0 {
        return baskets;
    }

    let mut baskets = baskets;
    for basket in baskets.iter_mut() {
        basket.sort();
    }
    baskets.sort();

    let key = (books.clone(), baskets.clone());

    if let Some(m_basket) = dp.get(&key) {
        return m_basket.clone();
    }

    let book = books.first().unwrap().clone();

    let mut hs: HashSet<Vec<Vec<Book>>> = HashSet::new();

    for (i, basket) in baskets.iter().enumerate() {
        if !basket.contains(&book) {
            let mut p_basket: Vec<Vec<Book>> = baskets
                .clone()
                .into_iter()
                .enumerate()
                .map(|(ii, bsk)| {
                    if i == ii {
                        let mut n_basket = basket.clone();
                        n_basket.push(book.clone());
                        n_basket
                    } else {
                        bsk.clone()
                    }
                })
                .collect();

            p_basket.sort();
            hs.insert(p_basket);
        }
    }

    // Heuristic to make it fast
    if hs.is_empty() {
        let mut n_baskets = baskets.clone();
        n_baskets.push(vec![book.clone()]);
        n_baskets.sort();
        hs.insert(n_baskets);
    }

    let mut min_basket = vec![];
    let mut min_cost = i32::MAX;
    for p_basket in hs.iter() {
        let p_baskets = find_min_basket(Vec::from(&books[1..]), p_basket.clone(), dp);

        let cost = p_baskets.iter().map(basket_cost).sum::<i32>();

        if cost < min_cost {
            min_basket = p_baskets;
            min_cost = cost;
        }
    }
    dp.insert(key, min_basket.clone());

    min_basket
}

fn total(books: Vec<Book>) -> i32 {
    // Heuristic
    let start_baskets: Vec<Vec<Book>> = vec![vec![]; 3];
    let min_basket = find_min_basket(books, start_baskets, &mut HashMap::new());
    // let min_basket = find_min_basket(books, vec![], &mut HashMap::new());
    min_basket
        .iter()
        .fold(0, |acc, basket| acc + basket_cost(basket))
}

fn main() {
    let books: Vec<Book> = BasketBuilder(vec![])
        .with_book(Book::First, 1)
        .with_book(Book::Second, 3)
        .with_book(Book::Third, 4)
        .with_book(Book::Fourth, 4)
        .with_book(Book::Fifth, 4)
        .build();
    let min_basket = find_min_basket(
        books.clone(),
        vec![vec![], vec![], vec![]],
        &mut HashMap::new(),
    );

    println!(
        "{:?}",
        vec![
            vec![Book::First],
            vec![Book::Second],
            vec![Book::Third],
            vec![Book::Third],
        ]
        .iter()
        .fold(0, |acc, basket| acc + basket_cost(basket))
    );

    // println!("{:?}", min_basket);
    // println!("{:?} - {}", total(books.clone()), books.len());
}

mod test;
