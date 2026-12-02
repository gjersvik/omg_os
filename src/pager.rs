pub const fn megabytes(mb: u64) -> u64 {
    mb * 1024 * 1024
}

pub const fn gigabytes(gb: u64) -> u64 {
    gb * 1024 * 1024 * 1024
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_i_counted_right() {
        let byte = 1;
        let kb = byte * 1024;
        let mb = kb * 1024;
        let gb = mb * 1024;

        assert_eq!(megabytes(1), mb);
        assert_eq!(gigabytes(1), gb);
    }
}
