//! Ensures `en-US` and `zh-CN` Fluent translation catalogs stay completely in sync.

#[test]
fn translations_are_complete() {
    assert_eq!(
        featherkit::i18n::translations().check(),
        Vec::<String>::new()
    );
}
