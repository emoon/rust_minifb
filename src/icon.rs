#[cfg(target_os = "linux")]
use std::convert::TryFrom;
#[cfg(target_os = "windows")]
use std::{ffi::OsStr, os::windows::prelude::OsStrExt, str::FromStr};

/// Represents a window icon
///
/// Different under Windows, Linux and MacOS
///
/// **Windows**: Icon can be created from a relative path string
///
/// **Linux / X11:** Icon can be created from an ARGB buffer
#[derive(Clone, Debug)]
pub enum Icon {
    /// UTF-16 path, `set_icon` adds the null terminator if it is missing
    Path(Vec<u16>),
    /// ARGB pixels in the `_NET_WM_ICON` layout
    Buffer(Vec<u64>),
}

#[cfg(target_os = "windows")]
impl FromStr for Icon {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.is_empty() {
            return Err("Path to icon cannot be empty!");
        }

        let path = OsStr::new(s)
            .encode_wide()
            //.chain(Some(0).into_iter())
            .chain(Some(0))
            .collect::<Vec<u16>>();

        Ok(Icon::Path(path))
    }
}

#[cfg(target_os = "linux")]
impl TryFrom<&[u64]> for Icon {
    type Error = &'static str;

    fn try_from(value: &[u64]) -> Result<Self, Self::Error> {
        if value.is_empty() {
            return Err("ARGB buffer cannot be empty!");
        }

        Ok(Icon::Buffer(value.to_vec()))
    }
}

#[cfg(all(test, target_os = "windows"))]
mod tests {
    use super::Icon;
    use std::str::FromStr;

    #[test]
    fn from_str_keeps_the_path() {
        let icon = Icon::from_str("icon.ico").unwrap();
        let expected: Vec<u16> = "icon.ico\0".encode_utf16().collect();
        match icon {
            Icon::Path(path) => assert_eq!(path, expected),
            other => panic!("expected a path icon, got {:?}", other),
        }
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::Icon;
    use std::convert::TryFrom;

    #[test]
    fn try_from_rejects_an_empty_buffer() {
        let empty: &[u64] = &[];
        assert!(Icon::try_from(empty).is_err());
    }

    #[test]
    fn try_from_copies_the_buffer() {
        let mut pixels: Vec<u64> = vec![1, 1, 0xFF00_FF00];
        let icon = Icon::try_from(pixels.as_slice()).unwrap();
        pixels[2] = 0;
        match icon {
            Icon::Buffer(buffer) => assert_eq!(buffer, [1, 1, 0xFF00_FF00]),
            other => panic!("expected a buffer icon, got {:?}", other),
        }
    }
}
