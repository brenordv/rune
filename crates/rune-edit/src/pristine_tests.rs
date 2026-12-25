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

/// Whether a plain field holding "abc" is still pristine after `edit`.
fn pristine_after(edit: impl FnOnce(&mut TextEdit)) -> bool {
    let mut e = TextEdit::new("abc");
    edit(&mut e);
    e.is_pristine()
}

#[test]
fn caret_moves_and_selection_keep_a_plain_field_pristine() {
    let mut e = TextEdit::new("abc");
    for key in [Key::Left, Key::Right, Key::Home, Key::End] {
        e.key(&k(key), None);
    }
    e.set_caret(1);
    e.set_selection(0, 2);
    assert!(e.is_pristine());
}

#[test]
fn user_edits_of_a_plain_field_clear_pristine() {
    assert!(!pristine_after(|e| typed(e, "x")), "one typed character");
    assert!(
        !pristine_after(|e| {
            e.set_single_line(false);
            let mods = Mods {
                shift: true,
                ..Mods::default()
            };
            e.key(
                &KeyEvent {
                    key: Key::Enter,
                    mods,
                },
                None,
            );
            assert_eq!(e.text, "abc\n");
        }),
        "one line break"
    );
    assert!(
        !pristine_after(|e| {
            e.set_selection(0, 1);
            assert!(e.drag_selection_to(3, false));
            assert_eq!(e.text, "bca");
        }),
        "one dragged selection"
    );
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
    assert!(
        !pristine_after(|e| {
            e.ime(&Ime::Commit("x".into()));
        }),
        "one IME commit"
    );
}

#[test]
fn an_insert_by_the_app_marks_a_plain_field_edited() {
    assert!(!pristine_after(|e| e.insert("x")));
}

#[test]
fn undo_back_to_the_value_leaves_a_plain_field_edited_until_the_app_replaces_it() {
    let mut e = TextEdit::new("abc");
    typed(&mut e, "x");
    e.undo();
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

#[test]
fn a_plain_field_typed_into_and_then_hidden_keeps_the_typed_text_on_the_next_key() {
    let mut e = TextEdit::new("abc");
    e.set_single_line(false);
    typed(&mut e, "x");
    e.set_secure(true);
    typed(&mut e, "y");
    assert_eq!(e.text, "abcxy");
}
