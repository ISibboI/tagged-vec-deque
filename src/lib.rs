//! An alternative to the standard libraries' [`VecDeque`] which is indexed with a custom type instead of [`usize`].
//!
//! This is useful to catch errors like using the wrong variable to index the `VecDeque`.

#![warn(missing_docs)]

use std::{
    collections::VecDeque,
    marker::PhantomData,
    ops::{Bound, RangeBounds},
};

use mapped_range_bounds::MappedRangeBounds;

pub use crate::index_iterator::IndexIterator;

#[cfg(feature = "binary-io")]
mod binary_io;
mod index_iterator;
mod mapped_range_bounds;
#[cfg(test)]
mod tests;
mod trait_impls;

/// A [`VecDeque`] wrapper that allows indexing only via the given `Index` type.
///
/// For actual operation, `Index` must implement [`From<usize>`] and [`Into<usize>`].
pub struct TaggedVecDeque<Index, Value> {
    index_type: PhantomData<Index>,
    vec_deque: VecDeque<Value>,
}

impl<Index, Value> TaggedVecDeque<Index, Value> {
    /// Creates a new empty `TaggedVecDeque`.
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates a new empty `TaggedVecDeque` with at least the specified capacity.
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            index_type: PhantomData,
            vec_deque: VecDeque::with_capacity(capacity),
        }
    }

    /// Returns the number of elements in the `TaggedVecDeque`.
    pub fn len(&self) -> usize {
        self.vec_deque.len()
    }

    /// Returns `true` if the `TaggedVecDeque` contains no elements.
    pub fn is_empty(&self) -> bool {
        self.vec_deque.is_empty()
    }

    /// Returns the total number of elements the `TaggedVecDeque` can hold without reallocating.
    pub fn capacity(&self) -> usize {
        self.vec_deque.capacity()
    }

    /// Returns the untagged slice of the `VecDeque` underlying this `TaggedVecDeque`.
    pub fn as_untagged_slices(&self) -> (&[Value], &[Value]) {
        self.vec_deque.as_slices()
    }

    /// Returns the untagged mutable slice of the `VecDeque` underlying this `TaggedVecDeque`.
    pub fn as_untagged_mut_slices(&mut self) -> (&mut [Value], &mut [Value]) {
        self.vec_deque.as_mut_slices()
    }

    /// Inserts the given value at the back of the `TaggedVecDeque`, returning its index.
    pub fn push_back(&mut self, value: Value) -> Index
    where
        Index: From<usize>,
    {
        let index = self.vec_deque.len().into();
        self.vec_deque.push_back(value);
        index
    }

    /// Insert a single value at the back of the `TaggedVecDeque` by constructing it in place.
    ///
    /// This method allows to create the value while already knowing its index.
    /// Returns the index.
    pub fn push_back_in_place(&mut self, value: impl FnOnce(Index) -> Value) -> Index
    where
        Index: From<usize>,
    {
        let index = self.vec_deque.len();
        self.vec_deque.push_back(value(index.into()));
        index.into()
    }

    /// Removes the value at the back of the `TaggedVecDeque` and returns it with its index.
    pub fn pop_back(&mut self) -> Option<(Index, Value)>
    where
        Index: From<usize>,
    {
        if let Some(value) = self.vec_deque.pop_back() {
            Some((self.vec_deque.len().into(), value))
        } else {
            None
        }
    }

    /// Inserts the given value at the front of the `TaggedVecDeque`, returning its index.
    pub fn push_front(&mut self, value: Value) -> Index
    where
        Index: From<usize>,
    {
        self.vec_deque.push_front(value);
        0.into()
    }

    /// Insert a single value at the front of the `TaggedVecDeque` by constructing it in place.
    ///
    /// This method allows to create the value while already knowing its index.
    /// Returns the index.
    pub fn push_front_in_place(&mut self, value: impl FnOnce(Index) -> Value) -> Index
    where
        Index: From<usize>,
    {
        let index = 0usize;
        self.vec_deque.push_front(value(index.into()));
        index.into()
    }

    /// Removes the value at the front of the `TaggedVecDeque` and returns it with its index.
    pub fn pop_front(&mut self) -> Option<(Index, Value)>
    where
        Index: From<usize>,
    {
        self.vec_deque.pop_front().map(|value| (0.into(), value))
    }

    /// Inserts the given `value` at position `index`, shifting all existing values in range `index..` one position to the right.
    pub fn insert(&mut self, index: Index, value: Value)
    where
        Index: Into<usize>,
    {
        self.vec_deque.insert(index.into(), value);
    }

    /*
    Enable once https://github.com/rust-lang/rust/issues/146975 is implemented.

    /// See [`VecDeque::splice`].
    pub fn splice<I: IntoIterator<Item = Value>>(
        &mut self,
        range: impl RangeBounds<Index>,
        replace_with: I,
    ) -> std::collections::vec_deque::Splice<'_, I::IntoIter>
    where
        usize: From<Index>,
        Index: Copy,
    {
        self.vec_deque
            .splice(MappedRangeBounds::new(range), replace_with)
    }
    */

    /// Retains only the values specified by the predicate.
    ///
    /// In other words, remove all values `v` for which `f(&v)` returns `false`.
    /// This method operates in place, visiting each value exactly once in the original order, and preserves the order of the retained values.
    pub fn retain(&mut self, f: impl FnMut(&Value) -> bool) {
        self.vec_deque.retain(f);
    }

    /// Removes the elements at the specified indices, shifting other elements to the left to fill gaps as required.
    ///
    /// The provided indices must be sorted.
    pub fn remove_multi(&mut self, indices: impl IntoIterator<Item = Index>)
    where
        Index: Into<usize> + Clone,
    {
        let mut indices = indices.into_iter().peekable();
        let mut current_index = 0;
        self.vec_deque.retain(|_| {
            if let Some(next_delete_index) = indices.peek() {
                let next_delete_index = next_delete_index.clone().into();
                let result = if next_delete_index == current_index {
                    indices.next();

                    if let Some(next_next_delete_index) = indices.peek() {
                        let next_next_delete_index: usize = next_next_delete_index.clone().into();
                        assert!(next_next_delete_index > next_delete_index);
                    }

                    false
                } else {
                    true
                };
                current_index += 1;
                result
            } else {
                true
            }
        });

        assert!(indices.next().is_none());
    }

    /// Returns a reference to the value at the given index, or `None` if the index is out of bounds.
    pub fn get(&self, index: Index) -> Option<&Value>
    where
        Index: Into<usize>,
    {
        self.vec_deque.get(index.into())
    }

    /// Returns an iterator over references to the entries of the `TaggedVecDeque`.
    ///
    /// The `range` specifies which subset of the entries to iterate over.
    /// Iterating over a partial range with this argument is more efficient than iterating over the whole `VecDeque` and skipping the unwanted entries, because the returned iterator does not support the skip optimisation.
    pub fn iter(
        &self,
        range: impl RangeBounds<Index>,
    ) -> impl DoubleEndedIterator<Item = (Index, &Value)> + ExactSizeIterator
    where
        Index: From<usize> + Copy,
        usize: From<Index>,
    {
        let range = MappedRangeBounds::new(range);
        let start_index_inclusive = match range.start_bound() {
            Bound::Included(index) => *index,
            Bound::Excluded(index) => (*index).checked_add(1).expect("start index overflow"),
            Bound::Unbounded => 0,
        };
        let end_index_exclusive = match range.end_bound() {
            Bound::Included(index) => (*index).checked_add(1).expect("end index overflow"),
            Bound::Excluded(index) => *index,
            Bound::Unbounded => self.vec_deque.len(),
        };

        self.vec_deque
            .iter()
            .enumerate()
            .skip(start_index_inclusive)
            .take(end_index_exclusive - start_index_inclusive)
            .map(|(index, value)| (index.into(), value))
    }

    /// Returns an iterator over mutable references to the entries of the `TaggedVecDeque`.
    ///
    /// The `range` specifies which subset of the entries to iterate over.
    /// Iterating over a partial range with this argument is more efficient than iterating over the whole `VecDeque` and skipping the unwanted entries, because the returned iterator does not support the skip optimisation.
    pub fn iter_mut(
        &mut self,
        range: impl RangeBounds<Index>,
    ) -> impl DoubleEndedIterator<Item = (Index, &mut Value)> + ExactSizeIterator
    where
        Index: From<usize> + Copy,
        usize: From<Index>,
    {
        let range = MappedRangeBounds::new(range);
        let start_index_inclusive = match range.start_bound() {
            Bound::Included(index) => *index,
            Bound::Excluded(index) => (*index).checked_add(1).expect("start index overflow"),
            Bound::Unbounded => 0,
        };
        let end_index_exclusive = match range.end_bound() {
            Bound::Included(index) => (*index).checked_add(1).expect("end index overflow"),
            Bound::Excluded(index) => *index,
            Bound::Unbounded => self.vec_deque.len(),
        };

        self.vec_deque
            .iter_mut()
            .enumerate()
            .skip(start_index_inclusive)
            .take(end_index_exclusive - start_index_inclusive)
            .map(|(index, value)| (index.into(), value))
    }

    /// Returns an iterator over references to the values of the `TaggedVecDeque`.
    pub fn iter_values(&self) -> std::collections::vec_deque::Iter<'_, Value> {
        self.vec_deque.iter()
    }

    /// Returns an iterator over mutable references to the values of the `TaggedVecDeque`.
    pub fn iter_values_mut(&mut self) -> std::collections::vec_deque::IterMut<'_, Value> {
        self.vec_deque.iter_mut()
    }

    /// Returns an iterator over the indices of the `TaggedVecDeque`.
    ///
    /// The `range` specifies which subset of the entries to iterate over.
    /// Iterating over a partial range with this argument is more efficient than iterating over the whole `VecDeque` and skipping the unwanted entries, because the returned iterator does not support the skip optimisation.
    pub fn iter_indices(&self, range: impl RangeBounds<Index>) -> IndexIterator<Index>
    where
        Index: From<usize> + Copy,
        usize: From<Index>,
    {
        let range = MappedRangeBounds::new(range);
        let start_index_inclusive = match range.start_bound() {
            Bound::Included(index) => *index,
            Bound::Excluded(index) => (*index).checked_add(1).expect("start index overflow"),
            Bound::Unbounded => 0,
        };
        let end_index_exclusive = match range.end_bound() {
            Bound::Included(index) => (*index).checked_add(1).expect("end index overflow"),
            Bound::Excluded(index) => *index,
            Bound::Unbounded => self.vec_deque.len(),
        };

        IndexIterator::new(start_index_inclusive, end_index_exclusive)
    }

    /// Consumes the `TaggedVecDeque`, returning an iterator over the entries.
    ///
    /// The `range` specifies which subset of the entries to iterate over.
    /// Iterating over a partial range with this argument is more efficient than iterating over the whole `VecDeque` and skipping the unwanted entries, because the returned iterator does not support the skip optimisation.
    pub fn into_iter(
        self,
        range: impl RangeBounds<Index>,
    ) -> impl DoubleEndedIterator<Item = (Index, Value)> + ExactSizeIterator
    where
        Index: From<usize> + Copy,
        usize: From<Index>,
    {
        let range = MappedRangeBounds::new(range);
        let start_index_inclusive = match range.start_bound() {
            Bound::Included(index) => *index,
            Bound::Excluded(index) => (*index).checked_add(1).expect("start index overflow"),
            Bound::Unbounded => 0,
        };
        let end_index_exclusive = match range.end_bound() {
            Bound::Included(index) => (*index).checked_add(1).expect("end index overflow"),
            Bound::Excluded(index) => *index,
            Bound::Unbounded => self.vec_deque.len(),
        };

        self.vec_deque
            .into_iter()
            .enumerate()
            .skip(start_index_inclusive)
            .take(end_index_exclusive - start_index_inclusive)
            .map(|(index, value)| (index.into(), value))
    }

    /// Consumes the `TaggedVecDeque`, returning an iterator over the values.
    pub fn into_values_iter(self) -> std::collections::vec_deque::IntoIter<Value> {
        self.vec_deque.into_iter()
    }
}
