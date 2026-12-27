//! Termux programs have their install location compiled in. Ours has exactly the same
//! length, so it can be replaced in place, even inside machine code files.

const ORIGINAL: &[u8] = b"/data/data/com.termux";
const OURS: &[u8] = b"/data/data/moop.phone";
const _: () = assert!(ORIGINAL.len() == OURS.len());

pub fn relocate(bytes: &mut [u8]) {
    let mut from = 0;
    while let Some(found) = find(&bytes[from..]) {
        let start = from + found;
        from = start + OURS.len();
        // Leave other apps such as com.termux.api alone.
        if !matches!(bytes.get(from), Some(b'.' | b'_' | b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9')) {
            bytes[start..from].copy_from_slice(OURS);
        }
    }
}

fn find(bytes: &[u8]) -> Option<usize> {
    bytes.windows(ORIGINAL.len()).position(|w| w[0] == b'/' && w == ORIGINAL)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replaces_every_location_without_moving_anything() {
        let mut bytes =
            b"\x7fELF\0/data/data/com.termux/files/usr/lib\0x/data/data/com.termux\0".to_vec();
        let length = bytes.len();
        relocate(&mut bytes);
        assert_eq!(bytes.len(), length);
        assert_eq!(
            bytes,
            b"\x7fELF\0/data/data/moop.phone/files/usr/lib\0x/data/data/moop.phone\0"
        );
    }

    #[test]
    fn leaves_other_apps_alone() {
        let mut bytes = b"/data/data/com.termux.api/files".to_vec();
        relocate(&mut bytes);
        assert_eq!(bytes, b"/data/data/com.termux.api/files");
    }
}
