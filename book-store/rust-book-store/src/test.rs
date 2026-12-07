#[cfg(test)]
pub mod test {
    use crate::{Book, basket_builder::BasketBuilder, total};

    #[test]
    fn fails_without_heuristics() {
        let books: Vec<Book> = BasketBuilder(vec![])
            .with_book(Book::First, 1)
            .with_book(Book::Second, 3)
            .with_book(Book::Third, 4)
            .with_book(Book::Fourth, 4)
            .with_book(Book::Fifth, 4)
            .build();
        let cost = total(books);
        assert_eq!(cost, 10240);
    }

    // tests from https://github.com/Kode-Rex/tddbuddy-reference-katas/tree/main/kata-potter
    #[test]
    fn kata_potter() {
        let books: Vec<Book> = BasketBuilder(vec![])
            .with_book(Book::First, 3)
            .with_book(Book::Second, 3)
            .with_book(Book::Third, 3)
            .with_book(Book::Fourth, 2)
            .with_book(Book::Fifth, 2)
            .build();
        let cost = total(books);
        assert_eq!(cost, 8120);

        let books: Vec<Book> = BasketBuilder(vec![])
            .with_book(Book::First, 2)
            .with_book(Book::Second, 2)
            .with_book(Book::Third, 2)
            .with_book(Book::Fourth, 1)
            .with_book(Book::Fifth, 1)
            .build();

        let cost = total(books);
        assert_eq!(cost, 5120);

        let books: Vec<Book> = BasketBuilder(vec![])
            .with_book(Book::First, 2)
            .with_book(Book::Second, 2)
            .with_book(Book::Third, 2)
            .with_book(Book::Fourth, 2)
            .with_book(Book::Fifth, 2)
            .build();

        let cost = total(books);
        assert_eq!(cost, 6000);

        let books: Vec<Book> = BasketBuilder(vec![])
            .with_book(Book::First, 2)
            .with_book(Book::Second, 1)
            .build();

        let cost = total(books);
        assert_eq!(cost, 2320);

        let books: Vec<Book> = BasketBuilder(vec![])
            .with_book(Book::First, 1)
            .with_book(Book::Second, 1)
            .with_book(Book::Third, 1)
            .with_book(Book::Fourth, 1)
            .with_book(Book::Fifth, 1)
            .build();

        let cost = total(books);
        assert_eq!(cost, 3000);

        let books: Vec<Book> = BasketBuilder(vec![])
            .with_book(Book::First, 1)
            .with_book(Book::Second, 1)
            .with_book(Book::Third, 1)
            .with_book(Book::Fourth, 1)
            .build();

        let cost = total(books);
        assert_eq!(cost, 2560);

        let books: Vec<Book> = BasketBuilder(vec![])
            .with_book(Book::First, 1)
            .with_book(Book::Second, 1)
            .with_book(Book::Third, 1)
            .build();

        let cost = total(books);
        assert_eq!(cost, 2160);

        let books: Vec<Book> = BasketBuilder(vec![])
            .with_book(Book::First, 1)
            .with_book(Book::Second, 1)
            .build();

        let cost = total(books);
        assert_eq!(cost, 1520);

        let books: Vec<Book> = BasketBuilder(vec![]).with_book(Book::First, 2).build();

        let cost = total(books);
        assert_eq!(cost, 1600);

        let books: Vec<Book> = BasketBuilder(vec![]).with_book(Book::First, 1).build();

        let cost = total(books);
        assert_eq!(cost, 800);
    }

    #[test]
    fn first_duplicated() {
        let books: Vec<Book> = BasketBuilder(vec![])
            .with_book(Book::First, 2)
            .with_book(Book::Second, 1)
            .with_book(Book::Third, 1)
            .with_book(Book::Fourth, 1)
            .with_book(Book::Fifth, 1)
            .build();

        assert_eq!(total(books), 3800);
    }

    #[test]
    fn first_second_duplicated() {
        let books: Vec<Book> = BasketBuilder(vec![])
            .with_book(Book::First, 2)
            .with_book(Book::Second, 2)
            .with_book(Book::Third, 1)
            .with_book(Book::Fourth, 1)
            .with_book(Book::Fifth, 1)
            .build();

        assert_eq!(total(books), 4520);
    }

    // tests from https://exercism.org/tracks/haskell/exercises/book-store/edit
    #[test]
    fn exercism_tests() {
        let books: Vec<Book> = BasketBuilder(vec![])
            .with_book(Book::First, 6)
            .with_book(Book::Second, 6)
            .with_book(Book::Third, 6)
            .with_book(Book::Fourth, 2)
            .with_book(Book::Fifth, 2)
            .build();

        assert_eq!(total(books), 14560);

        let books: Vec<Book> = BasketBuilder(vec![])
            .with_book(Book::First, 1)
            .with_book(Book::Second, 2)
            .with_book(Book::Third, 3)
            .with_book(Book::Fourth, 4)
            .with_book(Book::Fifth, 5)
            .build();

        assert_eq!(total(books), 10000);

        let books: Vec<Book> = BasketBuilder(vec![])
            .with_book(Book::First, 2)
            .with_book(Book::Second, 1)
            .with_book(Book::Third, 1)
            .with_book(Book::Fourth, 2)
            .with_book(Book::Fifth, 2)
            .build();

        assert_eq!(total(books), 5120);

        let books: Vec<Book> = BasketBuilder(vec![])
            .with_book(Book::First, 4)
            .with_book(Book::Second, 4)
            .with_book(Book::Third, 4)
            .with_book(Book::Fourth, 2)
            .with_book(Book::Fifth, 2)
            .build();

        assert_eq!(total(books), 10240);

        let books: Vec<Book> = BasketBuilder(vec![])
            .with_book(Book::First, 2)
            .with_book(Book::Second, 2)
            .with_book(Book::Third, 2)
            .with_book(Book::Fourth, 2)
            .with_book(Book::Fifth, 2)
            .build();

        assert_eq!(total(books), 6000);

        let books: Vec<Book> = BasketBuilder(vec![])
            .with_book(Book::First, 2)
            .with_book(Book::Second, 2)
            .with_book(Book::Third, 2)
            .with_book(Book::Fourth, 2)
            .with_book(Book::Fifth, 1)
            .build();

        assert_eq!(total(books), 5560);
    }

    #[test]
    fn len_100() {
        let books: Vec<Book> = BasketBuilder(vec![])
            .with_book(Book::First, 20)
            .with_book(Book::Second, 19)
            .with_book(Book::Third, 18)
            .with_book(Book::Fourth, 17)
            .with_book(Book::Fifth, 26)
            .build();

        assert_eq!(total(books), 62000);
    }
}
