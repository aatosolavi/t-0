//! What a printable key means in the workspace picker.

/// Shortcuts only exist while the filter is closed; once it is open every
/// printable key is text, so any workspace name can be typed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PickerKey {
    /// Open an empty filter (`/`).
    OpenFilter,
    /// Append to the filter, opening it if needed.
    Text(char),
    /// Agent chip, 1–9.
    Agent(u8),
    Favorite,
    Resume,
    Help,
    Settings,
    NewProject,
    Editor,
    Finder,
    CopyPath,
    GitHub,
}

pub fn classify(filter_open: bool, c: char) -> PickerKey {
    if filter_open {
        return PickerKey::Text(c);
    }
    match c {
        '/' => PickerKey::OpenFilter,
        '1'..='9' => PickerKey::Agent(c as u8 - b'0'),
        ' ' => PickerKey::Favorite,
        '.' => PickerKey::Resume,
        '?' => PickerKey::Help,
        's' | 'S' => PickerKey::Settings,
        'n' | 'N' => PickerKey::NewProject,
        'e' | 'E' => PickerKey::Editor,
        'f' | 'F' => PickerKey::Finder,
        'c' | 'C' => PickerKey::CopyPath,
        'g' | 'G' => PickerKey::GitHub,
        _ => PickerKey::Text(c),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_filter_takes_every_key_as_text() {
        for c in "concierge eve find git new site hadron-web-2 a/b .config ?".chars() {
            assert_eq!(classify(true, c), PickerKey::Text(c));
        }
    }

    #[test]
    fn slash_opens_the_filter_once() {
        assert_eq!(classify(false, '/'), PickerKey::OpenFilter);
        assert_eq!(classify(true, '/'), PickerKey::Text('/'));
    }

    #[test]
    fn shortcuts_work_while_the_filter_is_closed() {
        assert_eq!(classify(false, 'c'), PickerKey::CopyPath);
        assert_eq!(classify(false, 'N'), PickerKey::NewProject);
        assert_eq!(classify(false, '1'), PickerKey::Agent(1));
        assert_eq!(classify(false, '9'), PickerKey::Agent(9));
        assert_eq!(classify(false, ' '), PickerKey::Favorite);
    }

    #[test]
    fn other_keys_still_start_a_filter_directly() {
        assert_eq!(classify(false, 'l'), PickerKey::Text('l'));
        assert_eq!(classify(false, '0'), PickerKey::Text('0'));
    }
}
