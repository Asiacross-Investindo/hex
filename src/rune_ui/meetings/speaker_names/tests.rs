use super::*;

fn names() -> Names {
    let mut ui = crate::rune_ui::scenes::mac_fixture();
    scene(&mut ui);
    std::mem::take(&mut ui.meetings.names)
}

#[test]
fn save_waits_for_a_new_name_and_for_every_name_to_be_usable() {
    let mut names = names();
    let editor = names.editor.as_mut().unwrap();
    assert_eq!(typed(&editor.fields[2]), Err(NameProblem::Reserved));
    assert!(editor.to_save().is_none(), "one name can't be used");
    editor.fields[2] = TextEdit::new("**");
    assert_eq!(typed(&editor.fields[2]), Err(NameProblem::Nothing));
    editor.fields[2] = TextEdit::new("  ");
    assert_eq!(
        editor.to_save(),
        Some(vec![SpeakerName::parse("Dax"), None, None, None])
    );
    editor.fields[0] = TextEdit::default();
    assert!(editor.to_save().is_none(), "nothing is new");
}

#[test]
fn a_refused_save_keeps_what_was_typed_and_says_why() {
    let mut names = names();
    for refused in [
        NotSaved::Busy,
        NotSaved::Changed,
        NotSaved::Failed(color_eyre::eyre::eyre!("disk full")),
    ] {
        finish(&mut names, Err(refused));
        let editor = names.editor.as_ref().unwrap();
        assert!(editor.error.is_some());
        assert_eq!(editor.fields[0].text, "Dax");
    }
}

#[test]
fn a_save_that_left_the_export_alone_says_so_on_that_meeting() {
    for (export, said) in [
        (Export::LeftAlone, Some("preview-notes")),
        (Export::Current, None),
        // The manifest's own export error says this one.
        (Export::Failed, None),
    ] {
        let mut names = names();
        finish(&mut names, Ok(export));
        assert!(names.editor.is_none());
        assert_eq!(names.left_alone.as_deref(), said);
    }
}

#[test]
fn a_long_sample_is_cut_between_characters() {
    assert_eq!(shortened("Great."), "Great.");
    let cut = shortened(&"é".repeat(SAMPLE_CHARS + 1));
    assert_eq!(cut.chars().count(), SAMPLE_CHARS + 1);
    assert!(cut.ends_with('…'));
}
