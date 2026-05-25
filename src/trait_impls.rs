use std::{collections::VecDeque, fmt::Debug, hash::Hash, marker::PhantomData};

use crate::TaggedVecDeque;

impl<Index, Value> Extend<Value> for TaggedVecDeque<Index, Value> {
    fn extend<T: IntoIterator<Item = Value>>(&mut self, iter: T) {
        self.vec_deque.extend(iter);
    }
}

/////////////////////////////////////////
////// CONVERSIONS //////////////////////
/////////////////////////////////////////

impl<Index, Value> FromIterator<Value> for TaggedVecDeque<Index, Value> {
    fn from_iter<T: IntoIterator<Item = Value>>(iter: T) -> Self {
        Self {
            index_type: PhantomData,
            vec_deque: FromIterator::from_iter(iter),
        }
    }
}

impl<Index: From<usize> + Eq + Debug, Value> FromIterator<(Index, Value)>
    for TaggedVecDeque<Index, Value>
{
    fn from_iter<T: IntoIterator<Item = (Index, Value)>>(iter: T) -> Self {
        Self {
            index_type: PhantomData,
            vec_deque: FromIterator::from_iter(iter.into_iter().enumerate().map(
                |(expected_index, (actual_index, value))| {
                    assert_eq!(Index::from(expected_index), actual_index);
                    value
                },
            )),
        }
    }
}

impl<Index, Value> From<VecDeque<Value>> for TaggedVecDeque<Index, Value> {
    fn from(value: VecDeque<Value>) -> Self {
        Self {
            index_type: PhantomData,
            vec_deque: value,
        }
    }
}

impl<Index, Value> From<TaggedVecDeque<Index, Value>> for VecDeque<Value> {
    fn from(value: TaggedVecDeque<Index, Value>) -> Self {
        value.vec_deque
    }
}

impl<Index, Value> From<Vec<Value>> for TaggedVecDeque<Index, Value> {
    fn from(value: Vec<Value>) -> Self {
        Self {
            index_type: PhantomData,
            vec_deque: value.into(),
        }
    }
}

impl<Index, Value> From<TaggedVecDeque<Index, Value>> for Vec<Value> {
    fn from(value: TaggedVecDeque<Index, Value>) -> Self {
        value.vec_deque.into()
    }
}

/////////////////////////////////////////
////// STANDARD TRAITS //////////////////
/////////////////////////////////////////

impl<Index, Value: Debug> Debug for TaggedVecDeque<Index, Value> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "TaggedVecDeque{:?}", self.vec_deque)
    }
}

impl<Index, Value: Clone> Clone for TaggedVecDeque<Index, Value> {
    fn clone(&self) -> Self {
        Self {
            index_type: PhantomData,
            vec_deque: self.vec_deque.clone(),
        }
    }
}

impl<Index, Value> Default for TaggedVecDeque<Index, Value> {
    fn default() -> Self {
        Self {
            index_type: PhantomData,
            vec_deque: Default::default(),
        }
    }
}

impl<Index, Value: PartialEq> PartialEq for TaggedVecDeque<Index, Value> {
    fn eq(&self, other: &Self) -> bool {
        self.vec_deque == other.vec_deque
    }
}

impl<Index, Value: Eq> Eq for TaggedVecDeque<Index, Value> {}

impl<Index, Value: PartialOrd> PartialOrd for TaggedVecDeque<Index, Value> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.vec_deque.partial_cmp(&other.vec_deque)
    }
}

impl<Index, Value: Ord> Ord for TaggedVecDeque<Index, Value> {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.vec_deque.cmp(&other.vec_deque)
    }
}

impl<Index, Value: Hash> Hash for TaggedVecDeque<Index, Value> {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.vec_deque.hash(state);
    }
}

/////////////////////////////////////////
////// INDEXING /////////////////////////
/////////////////////////////////////////

impl<Index: Into<usize>, Value> std::ops::Index<Index> for TaggedVecDeque<Index, Value> {
    type Output = Value;

    fn index(&self, index: Index) -> &Self::Output {
        &self.vec_deque[index.into()]
    }
}

impl<Index: Into<usize>, Value> std::ops::IndexMut<Index> for TaggedVecDeque<Index, Value> {
    fn index_mut(&mut self, index: Index) -> &mut Self::Output {
        &mut self.vec_deque[index.into()]
    }
}
