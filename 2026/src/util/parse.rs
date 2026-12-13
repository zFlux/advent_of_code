//! Text-parsing shortcuts.

/// Every integer in `s`, in order, ignoring whatever surrounds them.
///
/// A `-` counts as a minus sign only when it isn't right after a digit, so ranges
/// like `3-5` give `[3, 5]` while `x=-4` gives `[-4]`.
pub fn ints(s: &str) -> Vec<i64> {
    let bytes = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let negative = bytes[i] == b'-'
            && bytes.get(i + 1).is_some_and(u8::is_ascii_digit)
            && (i == 0 || !bytes[i - 1].is_ascii_digit());
        if bytes[i].is_ascii_digit() || negative {
            let start = i;
            i += 1;
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
            out.push(s[start..i].parse().expect("integer out of range for i64"));
        } else {
            i += 1;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_integers() {
        assert_eq!(ints("p=0,4 v=-3,-12"), [0, 4, -3, -12]);
        assert_eq!(ints("3-5, 10-14"), [3, 5, 10, 14]);
        assert_eq!(ints("no numbers"), [] as [i64; 0]);
    }
}
