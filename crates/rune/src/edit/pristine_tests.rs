use super::*;

fn k(key: Key) -> KeyEvent {
    KeyEvent {
        key,
        mods: Mods::default(),
    }
}

fn typed(e: &mut TextEdit, s: &str) {
    e.key(&k(Key::Text(s.into())), None);
}

#[test]
fn caret_moves_and_selection_keep_a_plain_field_pristine() {
    let mut e = TextEdit::new("abc");
    for key in [Key::Left, Key::Right, Key::Home, Key::End] {
        e.key(&k(key), None);
    }
    e.key(
        &KeyEvent {
            key: Key::Left,
            mods: Mods {
                shift: true,
                ..Mods::default()
            },
        },
        None,
    );
    e.set_caret(1);
    e.set_selection(0, 2);
    assert!(e.is_pristine());
}

/// Whether a plain field holding "abc" is still pristine after `edit`.
fn pristine_after(edit: impl FnOnce(&mut TextEdit)) -> bool {
    let mut e = TextEdit::new("abc");
    edit(&mut e);
    e.is_pristine()
}

#[test]
fn every_user_edit_of_a_plain_field_clears_pristine() {
    assert!(!pristine_after(|e| typed(e, "x")), "one typed character");
    assert!(
        !pristine_after(|e| {
            e.key(&k(Key::Backspace), None);
        }),
        "one deletion"
    );
    assert!(
        !pristine_after(|e| {
            e.paste("x");
        }),
        "one paste"
    );
}

#[test]
fn undo_back_to_the_value_leaves_a_plain_field_edited_until_the_app_replaces_it() {
    let mut e = TextEdit::new("abc");
    typed(&mut e, "x");
    e.key(
        &KeyEvent {
            key: Key::Command('z'),
            mods: Mods {
                cmd: true,
                ..Mods::default()
            },
        },
        None,
    );
    assert_eq!(e.text, "abc");
    assert!(
        !e.is_pristine(),
        "undo restores the text, not the pristine state"
    );
    e.replace_text("abc");
    assert!(
        e.is_pristine(),
        "replace_text sets a value the user has not edited"
    );
}
