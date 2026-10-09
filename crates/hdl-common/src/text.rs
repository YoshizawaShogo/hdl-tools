//! ソーステキスト中の位置。

/// テキスト中のバイト位置、またはバイト長。
///
/// 1ファイルが 4 GB を超えても扱えるように `u64` で持つ。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct TextSize(u64);

impl TextSize {
    pub const fn new(raw: u64) -> Self {
        Self(raw)
    }

    pub const fn get(self) -> u64 {
        self.0
    }
}

/// バイト位置の半開区間 `[start, end)`。
///
/// `start <= end` が常に成り立つ。フィールドを公開せず [`TextRange::new`] で
/// 作らせることで、この約束を型の外から破れないようにしている。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct TextRange {
    start: TextSize,
    end: TextSize,
}

impl TextRange {
    /// # Panics
    ///
    /// `start > end` のとき。呼び出し側のバグなので、その場で止める。
    pub const fn new(start: TextSize, end: TextSize) -> Self {
        assert!(start.get() <= end.get(), "TextRange: start > end");
        Self { start, end }
    }

    pub const fn start(self) -> TextSize {
        self.start
    }

    pub const fn end(self) -> TextSize {
        self.end
    }

    pub const fn len(self) -> TextSize {
        TextSize::new(self.end.get() - self.start.get())
    }

    pub const fn is_empty(self) -> bool {
        self.start.get() == self.end.get()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn range(start: u64, end: u64) -> TextRange {
        TextRange::new(TextSize::new(start), TextSize::new(end))
    }

    #[test]
    fn len_is_end_minus_start() {
        assert_eq!(range(7, 10).len(), TextSize::new(3));
    }

    #[test]
    fn empty_range_is_allowed() {
        let r = range(5, 5);
        assert!(r.is_empty());
        assert_eq!(r.len(), TextSize::new(0));
    }

    #[test]
    fn handles_offsets_beyond_4gib() {
        let base = u64::from(u32::MAX) + 1;
        assert_eq!(range(base, base + 8).len(), TextSize::new(8));
    }

    #[test]
    #[should_panic(expected = "start > end")]
    fn rejects_reversed_range() {
        range(10, 7);
    }
}
