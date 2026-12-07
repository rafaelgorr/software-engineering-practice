use crate::Book;

pub struct BasketBuilder(pub Vec<Book>);
impl BasketBuilder {
    pub fn with_book(mut self, book: Book, count: usize) -> Self {
        self.0.append(&mut vec![book.clone(); count]);
        self
    }

    pub fn build(&mut self) -> Vec<Book> {
        self.0.clone()
    }
}

#[test]
fn test_build_baskets() {
    let books = BasketBuilder(vec![])
        .with_book(Book::First, 2)
        .with_book(Book::Second, 2)
        .with_book(Book::Third, 2)
        .with_book(Book::Fourth, 2)
        .with_book(Book::Fifth, 2)
        .build();

    assert_eq!(
        books,
        vec![
            Book::First,
            Book::First,
            Book::Second,
            Book::Second,
            Book::Third,
            Book::Third,
            Book::Fourth,
            Book::Fourth,
            Book::Fifth,
            Book::Fifth,
        ]
    );
}
