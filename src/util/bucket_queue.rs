//! A [bucket queue](https://en.wikipedia.org/wiki/Bucket_queue): a min-priority queue for small
//! non-negative integer priorities.
//!
//! Items are stored in one bucket per priority. `push` is O(1) (amortized), and `pop` scans
//! forward from the lowest bucket that may be non-empty. When priorities never drop below the
//! last popped one, all pops together cost O(number of items + max priority).
//!
//! Items with the same priority come out in LIFO order. There is no decrease-key: push the item
//! again with its new priority and skip outdated entries when they are popped.
//!
//! ```rust
//! use aoc::util::bucket_queue::BucketQueue;
//!
//! let mut queue = BucketQueue::new();
//! queue.push('c', 5);
//! queue.push('a', 1);
//! queue.push('b', 3);
//!
//! assert_eq!(queue.peek(), Some((&'a', 1)));
//! assert_eq!(queue.pop(), Some(('a', 1)));
//! assert_eq!(queue.pop(), Some(('b', 3)));
//!
//! // pushing below the last popped priority is allowed
//! queue.push('z', 0);
//! assert_eq!(queue.pop(), Some(('z', 0)));
//! assert_eq!(queue.pop(), Some(('c', 5)));
//! assert_eq!(queue.pop(), None);
//!
//! // the queue can be reused after it was emptied
//! queue.push('x', 20);
//! assert_eq!(queue.pop(), Some(('x', 20)));
//! assert_eq!(queue.peek(), None);
//! ```

/// A min-priority queue with `usize` priorities, stored as one `Vec` per priority.
pub struct BucketQueue<T> {
    buckets: Vec<Vec<T>>,
    /// No bucket below `ptr` is non-empty. `ptr` may point to an empty bucket or past the end.
    ptr: usize,
}

impl<T> Default for BucketQueue<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> BucketQueue<T> {
    /// Creates an empty queue. No memory is allocated until the first `push`.
    pub fn new() -> Self {
        Self {
            buckets: Vec::new(),
            ptr: 0,
        }
    }

    /// Adds `item` with the given `priority`, growing the bucket list if needed.
    pub fn push(&mut self, item: T, priority: usize) {
        if priority >= self.buckets.len() {
            self.buckets.resize_with(priority + 1, Vec::new);
        }
        self.buckets[priority].push(item);
        self.ptr = self.ptr.min(priority);
    }

    /// Removes and returns an item with the lowest priority, together with that priority,
    /// or `None` if the queue is empty.
    pub fn pop(&mut self) -> Option<(T, usize)> {
        while self.ptr < self.buckets.len() {
            if let Some(item) = self.buckets[self.ptr].pop() {
                return Some((item, self.ptr));
            }
            self.ptr += 1;
        }
        None
    }

    /// Returns the item that `pop` would return, without removing it.
    pub fn peek(&self) -> Option<(&T, usize)> {
        self.buckets[self.ptr.min(self.buckets.len())..]
            .iter()
            .enumerate()
            .find_map(|(k, b)| b.last().map(|item| (item, self.ptr + k)))
    }

    /// Removes all items, keeping the allocated buckets for reuse.
    pub fn clear(&mut self) {
        for b in &mut self.buckets {
            b.clear();
        }
        self.ptr = 0;
    }
}
