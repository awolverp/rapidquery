//! An internal little, panic-free, and faster version of `std::fmt::Write`

pub trait RqWrite {
    /// Writes a [`char`] into this writer.
    fn write(&mut self, val: char);

    /// Writes a string slice into this writer.
    fn write_str(&mut self, val: &str);

    /// Writes an [`itoa::Integer`] into this writer.
    #[inline(always)]
    fn write_int(&mut self, val: impl itoa::Integer) {
        self.write_str(itoa::Buffer::new().format(val))
    }

    /// Writes a [`zmij::Float`] into this writer.
    #[inline(always)]
    fn write_float(&mut self, val: impl zmij::Float) {
        self.write_str(zmij::Buffer::new().format(val))
    }

    /// Writes a [`std::fmt::Arguments<'_>`] into this writer.
    ///
    /// Prefer [`write_int`] and [`write_float`] when you have integer/float in
    /// your arguments. That way is so much faster.
    #[inline(always)]
    fn write_fmt(&mut self, args: std::fmt::Arguments<'_>) {
        let s = std::fmt::format(args);
        self.write_str(&s);
    }
}

impl RqWrite for String {
    #[inline(always)]
    fn write(&mut self, val: char) {
        self.push(val);
    }

    #[inline(always)]
    fn write_str(&mut self, val: &str) {
        self.push_str(val);
    }
}
