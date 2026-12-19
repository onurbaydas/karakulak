//! The largest unpartitioned area of a disk, for installing next to other
//! systems. Shared by karakulakd (the install page's disk list) and
//! karakulak-install (which partitions it).

/// The smallest disk, or free area, Karakulak installs to (bytes).
pub const MIN_SIZE: u64 = 10_000_000_000;

/// Partitions start on 1 MiB boundaries (in 512-byte sectors).
pub const ALIGN: u64 = 2048;

/// The largest free area between `first` and `last` (usable sectors,
/// inclusive) that `parts` (start, sectors) leave, aligned to 1 MiB:
/// (start, sectors).
pub fn largest(parts: &[(u64, u64)], first: u64, last: u64) -> Option<(u64, u64)> {
    let mut parts = parts.to_vec();
    parts.sort();
    let mut best: Option<(u64, u64)> = None;
    let mut from = first;
    let mut consider = |start: u64, end: u64| {
        // [start, end) aligned inwards.
        let start = start.div_ceil(ALIGN) * ALIGN;
        let end = end / ALIGN * ALIGN;
        if end > start && best.is_none_or(|(_, size)| end - start > size) {
            best = Some((start, end - start));
        }
    };
    for (start, sectors) in parts {
        consider(from, start.min(last + 1));
        from = from.max(start + sectors);
    }
    consider(from, last + 1);
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_disk() {
        // 10 GiB GPT disk: usable from 2048 to the backup table.
        let sectors = 10 * 1024 * 1024 * 2;
        let (start, size) = largest(&[], 2048, sectors - 34).unwrap();
        assert_eq!(start, 2048);
        assert_eq!(size, (sectors - 34) / ALIGN * ALIGN - 2048);
    }

    #[test]
    fn between_and_after_partitions() {
        let parts = [(2048, 1_048_576), (1_050_624, 20_000_000), (40_000_000, 1_000_000)];
        // Between the second and third: 21_050_624..40_000_000; after: 41_000_000..50_000_000.
        assert_eq!(largest(&parts, 2048, 49_999_999), Some((21_051_392, 18_948_096)));
    }

    #[test]
    fn full_disk() {
        assert_eq!(largest(&[(2048, 1_000_000)], 2048, 1_002_047), None);
    }
}
