//! The macOS text-editing keys (D164), one script for every Fini text field.
//! Each field's test focuses its field, then hands the script a way to read
//! the field's text. The script presses real keys (`simulate_keystrokes`)
//! and types a marker where the cursor should be, so it checks the cursor
//! by what the field then holds: nothing is read but the text.

use gpui::VisualTestContext;

fn keys(cx: &mut VisualTestContext, k: &str) {
    cx.simulate_keystrokes(k);
    cx.run_until_parked();
}

fn typed(cx: &mut VisualTestContext, s: &str) {
    cx.simulate_input(s);
    cx.run_until_parked();
}

/// Run the script in the focused, empty field. `read` returns its text.
pub fn single_line(cx: &mut VisualTestContext, field: &str, read: &mut dyn FnMut(&mut VisualTestContext) -> String) {
    let mut check = |cx: &mut VisualTestContext, step: &str, want: &str| {
        let got = read(cx);
        assert_eq!(got, want, "{field}: after {step}");
    };
    typed(cx, "one two three");
    check(cx, "typing", "one two three");

    // Moves: a marker typed where the cursor landed, then taken back.
    let moves: &[(&str, &str)] = &[
        ("alt-left", "one two |three"),
        ("alt-left alt-left", "one |two three"),
        ("alt-left alt-left alt-right", "one two| three"),
        ("cmd-left", "|one two three"),
        ("cmd-left cmd-right", "one two three|"),
        ("ctrl-a", "|one two three"),
        ("ctrl-a ctrl-e", "one two three|"),
        ("cmd-up", "|one two three"),
        ("cmd-up cmd-down", "one two three|"),
    ];
    for (k, want) in moves {
        keys(cx, "cmd-right");
        keys(cx, k);
        typed(cx, "|");
        check(cx, &format!("{k} then typing |"), want);
        keys(cx, "backspace");
        check(cx, &format!("{k}, |, backspace"), "one two three");
    }

    // Shift extends each move: typing replaces what it selected.
    keys(cx, "cmd-right alt-shift-left");
    typed(cx, "X");
    check(cx, "alt-shift-left then X", "one two X");
    keys(cx, "cmd-left alt-shift-right");
    typed(cx, "Y");
    check(cx, "alt-shift-right then Y", "Y two X");
    keys(cx, "cmd-right cmd-shift-left");
    typed(cx, "Z");
    check(cx, "cmd-shift-left then Z", "Z");
    typed(cx, " a b");
    keys(cx, "cmd-left cmd-shift-right");
    typed(cx, "W");
    check(cx, "cmd-shift-right then W", "W");
    typed(cx, " a");
    keys(cx, "ctrl-shift-a");
    typed(cx, "V");
    check(cx, "ctrl-shift-a then V", "V");
    typed(cx, " a");
    keys(cx, "cmd-left ctrl-shift-e");
    typed(cx, "U");
    check(cx, "ctrl-shift-e then U", "U");
    typed(cx, " a");
    keys(cx, "cmd-shift-up");
    typed(cx, "T");
    check(cx, "cmd-shift-up then T", "T");
    typed(cx, " a");
    keys(cx, "cmd-left cmd-shift-down");
    typed(cx, "S");
    check(cx, "cmd-shift-down then S", "S");

    // Deletes.
    keys(cx, "backspace");
    typed(cx, "one two three");
    keys(cx, "alt-backspace");
    check(cx, "alt-backspace", "one two ");
    keys(cx, "alt-backspace");
    check(cx, "a second alt-backspace", "one ");
    typed(cx, "two three");
    keys(cx, "cmd-left alt-delete");
    check(cx, "alt-delete (⌥fn⌫) at the start", " two three");
    keys(cx, "alt-delete");
    check(cx, "a second alt-delete", " three");
    keys(cx, "cmd-right");
    typed(cx, " four");
    keys(cx, "alt-left cmd-backspace");
    check(cx, "cmd-backspace", "four");
    keys(cx, "cmd-left ctrl-k");
    check(cx, "ctrl-k", "");
}

/// The multi-line part, in a body: line moves stop at the line, document
/// moves do not, and ⌃K at a line's end joins the next line.
pub fn multi_line(cx: &mut VisualTestContext, field: &str, read: &mut dyn FnMut(&mut VisualTestContext) -> String) {
    let mut check = |cx: &mut VisualTestContext, step: &str, want: &str| {
        let got = read(cx);
        assert_eq!(got, want, "{field}: after {step}");
    };
    typed(cx, "ab cd");
    keys(cx, "enter");
    typed(cx, "ef gh");
    let base = "ab cd\nef gh";
    check(cx, "typing two lines", base);
    let moves: &[(&str, &str)] = &[
        ("cmd-left", "ab cd\n|ef gh"),
        ("ctrl-a", "ab cd\n|ef gh"),
        ("cmd-up", "|ab cd\nef gh"),
        ("cmd-up cmd-right", "ab cd|\nef gh"),
        ("cmd-up ctrl-e", "ab cd|\nef gh"),
        ("cmd-up cmd-down", "ab cd\nef gh|"),
    ];
    for (k, want) in moves {
        keys(cx, "cmd-down");
        keys(cx, k);
        typed(cx, "|");
        check(cx, &format!("{k} then typing |"), want);
        keys(cx, "backspace");
        check(cx, &format!("{k}, |, backspace"), base);
    }
    keys(cx, "cmd-down cmd-backspace");
    check(cx, "cmd-backspace on the second line", "ab cd\n");
    typed(cx, "ef gh");
    keys(cx, "cmd-up cmd-right ctrl-k");
    check(cx, "ctrl-k at the first line's end joins the lines", "ab cdef gh");
    keys(cx, "cmd-left ctrl-k");
    check(cx, "ctrl-k at the start", "");
}
