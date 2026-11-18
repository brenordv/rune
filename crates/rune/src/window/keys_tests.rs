use super::*;
use crate::{Cx, El, Env, PhysicalInput, PhysicalKeyCode, Runtime, TextEdit, TextStyle, text_input};

#[derive(Default)]
struct Field { edit: TextEdit, opened: bool }

fn field(s: &Field, _: &mut Cx<Field>) -> El {
    text_input(&s.edit, TextStyle::new(14.0, 400.0)).key("reply").size(200.0, 40.0)
        .on_edit(|s: &mut Field| &mut s.edit)
}

#[test]
fn dvorak_shift_command_o_reaches_the_app_with_a_field_focused() {
    let mut rt = Runtime::new(Field::default(), field, (200.0, 40.0), Env::new(true, 1.0));
    rt.on_key = Some(|s, ev, _| {
        if ev.key == Key::Command('o') && ev.mods.shift {
            s.opened = true;
            return true;
        }
        false
    });
    rt.frame(0.0);
    let (x, y) = rt.find("reply").unwrap();
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(0.0);
    // Dvorak O lives on ANSI S; the logical chord must win over that position.
    let command = if cfg!(target_os = "macos") { ModifiersState::SUPER } else { ModifiersState::CONTROL };
    let logical = map_key(&WKey::Character("O".into()), command | ModifiersState::SHIFT).unwrap();
    rt.physical_with_fallback(PhysicalInput::Key {
        key: PhysicalKeyCode::KeyS, mods: logical.mods, pressed: true, repeat: false,
    }, Some(logical));
    rt.frame(0.0);
    assert!(rt.state.opened);
    assert!(rt.state.edit.text.is_empty(), "the chord did not type into the field");
}

/// What `logical` with `text` and modifiers `m` types after [`with_typed_text`].
fn typed(logical: WKey, text: Option<&str>, m: ModifiersState) -> Option<Key> {
    with_typed_text(&logical, map_key(&logical, m), text, m).map(|ev| ev.key.clone())
}

#[test]
fn a_dead_keys_character_types_on_the_press_after_it() {
    let quote = WKey::Dead(Some('\''));
    for (logical, text, want) in [
        (WKey::Named(NamedKey::Space), "'", "'"),
        (WKey::Character("s".into()), "'s", "'s"),
        (quote, "''", "''"),
        (WKey::Character("@".into()), "´@", "´@"),
    ] {
        assert_eq!(typed(logical.clone(), Some(text), ModifiersState::empty()), Some(Key::Text(want.into())), "{logical:?} with {text:?}");
    }
}

#[test]
fn a_press_with_no_dead_key_text_keeps_its_key() {
    let command = if cfg!(target_os = "macos") { ModifiersState::SUPER } else { ModifiersState::CONTROL };
    assert_eq!(typed(WKey::Named(NamedKey::Space), Some("'"), command), Some(Key::Text(" ".into())), "a chord keeps its key");
    assert_eq!(typed(WKey::Unidentified(winit::keyboard::NativeKey::Unidentified), Some("é"), ModifiersState::empty()), None, "an unnamed key types nothing");
    assert_eq!(typed(WKey::Named(NamedKey::Process), Some("é"), ModifiersState::empty()), None, "an input method's key types nothing");
    assert_eq!(typed(WKey::Dead(Some('\'')), Some("'\u{1b}"), ModifiersState::empty()), None, "a control character types nothing");
    assert_eq!(typed(WKey::Named(NamedKey::Space), None, ModifiersState::empty()), Some(Key::Text(" ".into())), "no text keeps the key");
}

#[test]
fn dvorak_paste_uses_the_logical_character_not_the_physical_period() {
    let mut rt = Runtime::new(Field::default(), field, (200.0, 40.0), Env::new(true, 1.0));
    rt.frame(0.0);
    let (x, y) = rt.find("reply").unwrap();
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(0.0);
    // macOS supplies charactersIgnoringModifiers="v" at ANSI Period (47)
    // on Dvorak, including a synthesized Command-V from a dictation app.
    let command = if cfg!(target_os = "macos") { ModifiersState::SUPER } else { ModifiersState::CONTROL };
    let logical = map_key(&WKey::Character("v".into()), command).unwrap();
    assert_eq!(logical.key, Key::Command('v'));
    rt.physical_with_fallback(PhysicalInput::Key {
        key: PhysicalKeyCode::Period, mods: logical.mods, pressed: true, repeat: false,
    }, Some(logical));
    rt.frame(0.0);
    let target = rt.paste_request.take().expect("Dvorak Command-V requests the clipboard");
    rt.paste_result(target, crate::ClipboardContent::new("Dictated reply"));
    rt.frame(0.0);
    assert_eq!(rt.state.edit.text, "Dictated reply");
}
