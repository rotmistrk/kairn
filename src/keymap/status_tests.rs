// Marker for mcp-lint: #[cfg(test)]
//! What the status bar shows of the bindings: folding, solo, menus, and
//! prefixes that move with their bindings.

use std::time::Duration;

use txv_core::keymap::KeySeq;

use super::*;

fn registered() -> BindingRegistry {
    txv_widgets::tiled_workspace::register_commands();
    crate::commands::register_commands();
    let (reg, errors) = default_registry();
    assert!(errors.is_empty(), "bad defaults: {errors:?}");
    reg
}

fn layout(entries: &[StatusEntry]) -> StatusLayout {
    StatusLayout::new(entries.to_vec())
}

fn texts(line: &StatusLine) -> Vec<String> {
    line.items().iter().map(|i| i.text().to_string()).collect()
}

fn typed(ctx: &mut KeyContext, class: &str, keys: &str) {
    let seq = KeySeq::parse(keys).unwrap_or_else(|e| panic!("{keys}: {e}"));
    ctx.set_pending(class, seq.keys());
}

#[test]
fn two_commands_fold_into_their_prefix_and_a_solo_one_stays() {
    let reg = registered();
    let entries = [
        StatusEntry::new("split-h"),
        StatusEntry::new("split-v"),
        StatusEntry::new("close-other").solo(),
    ];
    let line = compose(&reg, &layout(&entries), &KeyContext::default());
    assert_eq!(texts(&line), ["~C-w~…", "~C-w o~:close-other"]);
    assert!(!line.is_menu());
}

#[test]
fn a_listed_prefix_takes_the_entry_priority_else_its_own() {
    let reg = registered();
    let line = compose(&reg, &layout(&[StatusEntry::new("win")]), &KeyContext::default());
    assert_eq!(line.items().iter().map(StatusItem::priority).collect::<Vec<_>>(), [6]);
    let entry = StatusEntry::new("win").with_priority(2);
    let line = compose(&reg, &layout(&[entry]), &KeyContext::default());
    assert_eq!(line.items().iter().map(StatusItem::priority).collect::<Vec<_>>(), [2]);
}

#[test]
fn an_opened_listed_prefix_is_a_menu_with_a_header() {
    let reg = registered();
    let mut ctx = KeyContext::default();
    typed(&mut ctx, GLOBAL, "C-w");
    let line = compose(&reg, &layout(&[StatusEntry::new("win")]), &ctx);
    assert!(line.is_menu());
    assert_eq!(line.header(), Some("win:"));
    assert_eq!(texts(&line).first().map(String::as_str), Some("~s~:split-h"));
    assert_eq!(texts(&line).len(), 9, "every C-w key: {:?}", texts(&line));
}

#[test]
fn a_view_class_shows_only_while_active() {
    let reg = registered();
    let entries = [StatusEntry::new("file")];
    assert!(compose(&reg, &layout(&entries), &KeyContext::default())
        .items()
        .is_empty());
    let mut ctx = KeyContext::default();
    ctx.set_view_classes(&["tree"]);
    assert_eq!(texts(&compose(&reg, &layout(&entries), &ctx)), ["~M-f~:File"]);
}

#[test]
fn moving_a_prefix_moves_its_declaration() {
    let mut reg = registered();
    let moved = apply_key_setting(&mut reg, PREFIX_SETTING.0, "C-a");
    assert!(moved.is_ok(), "{moved:?}");
    let line = compose(&reg, &layout(&[StatusEntry::new("win")]), &KeyContext::default());
    assert_eq!(texts(&line), ["~C-a~…"]);
}

#[test]
fn by_default_a_menu_pages_by_itself_and_has_no_paging_key() {
    let layout = default_bindings().layout(Clone::clone).unwrap_or_default();
    assert_eq!(layout.paging_every(), Some(Duration::from_secs(2)));
    assert_eq!(layout.paging_key(), None);
}

fn forms(line: &StatusLine, form: LabelForm) -> Vec<String> {
    line.items().iter().map(|i| i.text_in(form).to_string()).collect()
}

#[test]
fn a_short_label_comes_from_the_entry_else_the_binding_else_the_long_one() {
    let mut reg = registered();
    let spec = BindSpec::new(GLOBAL, "F9", "build")
        .with_label("~%k~:Build")
        .with_short("~%k~:B");
    assert!(reg.bind(&spec, &|_| false).is_ok());
    let from_binding = [
        StatusEntry::new("build"),
        StatusEntry::new("help").with_label(Some("~%k~:Help".into())),
    ];
    let line = compose(&reg, &layout(&from_binding), &KeyContext::default());
    assert_eq!(forms(&line, LabelForm::Compact), ["~F9~:B", "~F1~:Help"]);
    let from_entry = [StatusEntry::new("build").with_short(Some("~%k~:Bld".into()))];
    let line = compose(&reg, &layout(&from_entry), &KeyContext::default());
    assert_eq!(
        forms(&line, LabelForm::Expanded),
        ["~F9~:Build"],
        "the long one stays the binding's"
    );
    assert_eq!(forms(&line, LabelForm::Compact), ["~F9~:Bld"]);
}

#[test]
fn the_keys_only_form_keeps_a_prefix_recognisable() {
    let reg = registered();
    let entries = [StatusEntry::new("help"), StatusEntry::new("win")];
    let line = compose(&reg, &layout(&entries), &KeyContext::default());
    assert_eq!(forms(&line, LabelForm::Abbr), ["~F1~", "~C-w~…"]);
}

#[test]
fn verbosity_words_round_trip_and_a_bad_one_is_an_error() {
    for word in ["auto", "expanded", "compact", "abbr"] {
        let parsed: Result<Verbosity, String> = word.parse();
        assert_eq!(parsed.map(|v| v.to_string()).as_deref(), Ok(word));
    }
    let bad: Result<Verbosity, String> = "tiny".parse();
    assert!(bad.is_err_and(|e| e.contains("tiny") && e.contains("compact")));
}
