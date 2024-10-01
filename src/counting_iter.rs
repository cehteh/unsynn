/// A counting iterator that wraps another iterator and counts the number of items it has produced.
///
/// The count starts at 0 and is incremented by 1 each time the `next` method produces an element.
/// The count can be accessed using the `get_count` method and adjusted using the `get_count_mut` method.
///
/// # Example
///
/// ```
/// use unsynn::IntoCountingIterator;
/// let v = vec!["a", "b", "c"];
/// let mut iter = v.into_counting_iter();
/// assert_eq!(iter.next(), Some("a"));
/// assert_eq!(iter.next(), Some("b"));
/// assert_eq!(iter.next(), Some("c"));
/// assert_eq!(iter.next(), None);
/// assert_eq!(iter.get_count(), 3);
/// ```
#[derive(Clone)]
pub struct CountingIterator<T: Iterator> {
    iter: T,
    count: usize,
}

/// A trait for converting an iterator into a `CountingIterator`.
pub trait IntoCountingIterator: IntoIterator {
    /// Converts any iterator into a `CountingIterator`.
    fn into_counting_iter(self) -> CountingIterator<<Self as IntoIterator>::IntoIter>
    where
        Self: Sized;
}

impl<T: IntoIterator> IntoCountingIterator for T {
    fn into_counting_iter(self) -> CountingIterator<<Self as IntoIterator>::IntoIter>
    where
        Self: Sized,
    {
        CountingIterator {
            iter: self.into_iter(),
            count: 0,
        }
    }
}

impl<T: Iterator> Iterator for CountingIterator<T> {
    type Item = T::Item;

    fn next(&mut self) -> Option<Self::Item> {
        self.iter.next().map(|item| {
            self.count += 1;
            item
        })
    }
}

impl<T: Iterator> CountingIterator<T> {
    /// Returns the number of items that have been produced by the iterator.
    pub const fn get_count(&self) -> usize {
        self.count
    }

    /// Returns a mutable reference to the number of items that have been produced by the iterator.
    pub fn get_count_mut(&mut self) -> &mut usize {
        &mut self.count
    }
}

#[test]
fn test_counting_iterator() {
    let v = vec!["a", "b", "c"];
    let mut iter = v.into_iter().into_counting_iter();
    assert_eq!(iter.next(), Some("a"));
    assert_eq!(iter.next(), Some("b"));
    assert_eq!(iter.next(), Some("c"));
    assert_eq!(iter.next(), None);
    assert_eq!(iter.next(), None);
    assert_eq!(iter.get_count(), 3);
}
