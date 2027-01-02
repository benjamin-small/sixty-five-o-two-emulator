//! Bytes that copies share until one of them changes.

use alloc::sync::Arc;
use alloc::vec::Vec;

const SIZE: usize = 4096;

type Page = [u8; SIZE];

/// A row of bytes, kept in pages of 4 KB.
///
/// Copying one is quick and takes little room: both copies use the same pages, and get
/// their own only of what they change after that. This is what makes it cheap to keep many
/// moments of a PC, with its 16 MB of memory and all its files.
#[derive(Clone, Default)]
pub struct Pages {
    pages: Vec<Arc<Page>>,
    len: usize,
}

impl Pages {
    /// This many zeros.
    pub fn zeros(len: usize) -> Self {
        let mut pages = Self::default();
        pages.resize(len);
        pages
    }

    /// How many bytes there are.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Whether there are none.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// The byte at an offset, or `None` past the end.
    #[inline(always)]
    pub fn get(&self, offset: usize) -> Option<u8> {
        if offset >= self.len {
            return None;
        }
        Some(self.pages[offset / SIZE][offset % SIZE])
    }

    /// Change the byte at an offset. Past the end, nothing happens.
    #[inline(always)]
    pub fn set(&mut self, offset: usize, value: u8) {
        if offset < self.len {
            Arc::make_mut(&mut self.pages[offset / SIZE])[offset % SIZE] = value;
        }
    }

    /// `N` bytes in a row, if they are all in one page.
    #[inline(always)]
    pub(crate) fn row<const N: usize>(&self, offset: usize) -> Option<[u8; N]> {
        let start = offset % SIZE;
        if offset >= self.len || start > SIZE - N {
            return None;
        }
        self.pages[offset / SIZE][start..start + N].try_into().ok()
    }

    /// Change `N` bytes in a row. Returns whether they are all in one page, or nothing has
    /// changed.
    #[inline(always)]
    pub(crate) fn set_row<const N: usize>(&mut self, offset: usize, bytes: [u8; N]) -> bool {
        let start = offset % SIZE;
        if offset >= self.len || start > SIZE - N {
            return false;
        }
        Arc::make_mut(&mut self.pages[offset / SIZE])[start..start + N].copy_from_slice(&bytes);
        true
    }

    /// Up to `len` bytes from an offset. There are fewer near the end.
    pub fn read(&self, offset: usize, len: usize) -> Vec<u8> {
        let end = offset.saturating_add(len).min(self.len);
        let mut bytes = Vec::with_capacity(end.saturating_sub(offset));
        let mut at = offset;
        while at < end {
            let start = at % SIZE;
            let stop = SIZE.min(start + end - at);
            bytes.extend_from_slice(&self.pages[at / SIZE][start..stop]);
            at += stop - start;
        }
        bytes
    }

    /// Replace the bytes from an offset on, and add what goes past the end. If the offset is
    /// past the end itself, there are zeros up to it.
    pub fn write(&mut self, offset: usize, bytes: &[u8]) {
        if bytes.is_empty() {
            return;
        }
        if offset + bytes.len() > self.len {
            self.resize(offset + bytes.len());
        }
        let (mut at, mut rest) = (offset, bytes);
        while !rest.is_empty() {
            let start = at % SIZE;
            let (now, later) = rest.split_at(rest.len().min(SIZE - start));
            let page = Arc::make_mut(&mut self.pages[at / SIZE]);
            page[start..start + now.len()].copy_from_slice(now);
            at += now.len();
            rest = later;
        }
    }

    /// Cut off the end, or add zeros to it.
    pub fn resize(&mut self, len: usize) {
        let count = len.div_ceil(SIZE);
        if len < self.len {
            self.pages.truncate(count);
            // What comes back later must be zeros again.
            if !len.is_multiple_of(SIZE) {
                Arc::make_mut(&mut self.pages[count - 1])[len % SIZE..].fill(0);
            }
        } else if count > self.pages.len() {
            self.pages.resize(count, Arc::new([0; SIZE]));
        }
        self.len = len;
    }

    /// All of the bytes.
    pub fn to_vec(&self) -> Vec<u8> {
        self.read(0, self.len)
    }

    /// How many bytes of memory this has to itself, that no copy shares.
    pub fn unshared(&self) -> usize {
        let own = self
            .pages
            .iter()
            .filter(|page| Arc::strong_count(page) == 1);
        own.count() * SIZE
    }
}

impl From<&[u8]> for Pages {
    fn from(bytes: &[u8]) -> Self {
        let mut pages = Self::default();
        pages.write(0, bytes);
        pages
    }
}

impl PartialEq for Pages {
    fn eq(&self, other: &Self) -> bool {
        let mut pairs = self.pages.iter().zip(&other.pages);
        self.len == other.len && pairs.all(|(one, two)| Arc::ptr_eq(one, two) || one == two)
    }
}

impl Eq for Pages {}

impl core::fmt::Debug for Pages {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "Pages({} bytes)", self.len)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_copy_shares_all_but_what_changes() {
        let mut one = Pages::zeros(100 * SIZE);
        one.write(0, &alloc::vec![7; 100 * SIZE]);
        let two = one.clone();
        assert_eq!(one.unshared(), 0);
        one.set(5 * SIZE + 1, 8);
        assert_eq!(one.unshared(), SIZE);
        assert_eq!(
            (two.get(5 * SIZE + 1), one.get(5 * SIZE + 1)),
            (Some(7), Some(8))
        );
        assert_ne!(one, two);
    }

    #[test]
    fn writing_and_reading_go_across_pages() {
        let mut pages = Pages::zeros(10);
        pages.write(SIZE - 2, &[1, 2, 3, 4]);
        assert_eq!(pages.len(), SIZE + 2);
        assert_eq!(pages.read(SIZE - 3, 100), [0, 1, 2, 3, 4]);
        assert_eq!(pages.row::<4>(SIZE - 2), None);
        assert_eq!(pages.row::<2>(SIZE - 2), Some([1, 2]));
    }

    #[test]
    fn what_was_cut_off_comes_back_as_zeros() {
        let mut pages = Pages::from(&[1, 2, 3][..]);
        pages.resize(1);
        pages.resize(3);
        assert_eq!(pages.to_vec(), [1, 0, 0]);
        assert_eq!((pages.get(2), pages.get(3)), (Some(0), None));
    }
}
