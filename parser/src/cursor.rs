use std::ops::Index;

use thiserror::Error;

#[derive(Error, Debug, PartialEq)]
pub enum CursorError {
    #[error("Cursor requires a non-empty collection")]
    Empty,
    #[error("Cannot navigate to out-of-bounds position: {0}")]
    OutOfBounds(usize),
    #[error("Tried to go to a negative index")]
    NegativeIndex,
}

type Result<T> = std::result::Result<T, CursorError>;

pub trait Cursor {
    type Item;

    fn position(&self) -> usize;
    fn set_position(&mut self, index: usize) -> Result<()>;
    fn peek_index(&self, index: usize) -> Result<&Self::Item>;

    fn go(&mut self, index: usize) -> Result<&Self::Item> {
        self.set_position(index)?;
        Ok(self.current())
    }

    fn current(&self) -> &Self::Item {
        self.peek_index(self.position())
            .expect("Current position is out of bounds")
    }

    fn next<'a>(&'a mut self) -> Result<&'a Self::Item> {
        self.go(self.position() + 1)
    }
    fn prev(&mut self) -> Result<&Self::Item> {
        self.go(self
            .position()
            .checked_sub(1)
            .ok_or(CursorError::NegativeIndex)?)
    }

    fn peek_next(&self) -> Result<&Self::Item> {
        self.peek_index(self.position() + 1)
    }
    fn peek_prev(&self) -> Result<&Self::Item> {
        self.peek_index(
            self.position()
                .checked_sub(1)
                .ok_or(CursorError::NegativeIndex)?,
        )
    }
}

#[derive(Clone, Copy)]
pub struct SliceCursor<'a, T> {
    data: &'a [T],
    index: usize,
}

impl<'a, T> SliceCursor<'a, T> {
    pub fn new(slice: &'a [T]) -> Result<Self> {
        if slice.is_empty() {
            return Err(CursorError::Empty);
        }
        Ok(Self {
            data: slice,
            index: 0,
        })
    }
}

impl<'a, T> Cursor for SliceCursor<'a, T> {
    type Item = T;

    fn position(&self) -> usize {
        self.index
    }
    fn set_position(&mut self, index: usize) -> Result<()> {
        if index < self.data.len() {
            self.index = index;
            Ok(())
        } else {
            Err(CursorError::OutOfBounds(index))
        }
    }
    fn peek_index(&self, index: usize) -> Result<&Self::Item> {
        self.data.get(index).ok_or(CursorError::OutOfBounds(index))
    }
}

impl<'a, T> IntoIterator for SliceCursor<'a, T> {
    type IntoIter = std::slice::Iter<'a, T>;
    type Item = &'a T;

    fn into_iter(self) -> Self::IntoIter {
        self.data[self.index..].iter()
    }
}

#[cfg(test)]
mod tests {
    use crate::cursor::{Cursor, SliceCursor};

    #[test]
    fn test_example() {
        let nums = (0..10).collect::<Vec<_>>();
        let slice = nums.as_slice();
        let mut cursor = SliceCursor::new(slice).unwrap();

        assert_eq!(cursor.current(), &0);
        assert_eq!(cursor.next(), Ok(&1));
    }

    #[test]
    fn test_iterating() {
        let nums = (0..10).collect::<Vec<_>>();
        let slice = nums.as_slice();
        let cursor = SliceCursor::new(slice).unwrap();

        let result = cursor.into_iter().copied().collect::<Vec<_>>();
        assert_eq!(nums, result);
    }
}
