//! LLP 1075.003 §9.11, §9.13: `navigationDetent` takes UIKit's named
//! detents, CSS's `fit-content`, positive point heights and percentages of
//! the sheet's maximum, space-separated; a literal with any other word is
//! refused, `fit-content` goes alone or before `large`, and the others
//! ascend: point heights, then shares, then `large`.

#[test]
fn the_detent_words_lower_and_others_are_refused() {
    let compile = |value: &str| {
        contract::compile(&format!(
            "component App\n  view\n    column navigationKey=\"a\" navigationPresentation=\"modal\" navigationDetent=\"{value}\"\n"
        ))
    };
    for value in [
        "",
        "large",
        "medium large",
        "300 large",
        "fit-content",
        "fit-content large",
        "medium fit-content",
        "50% fit-content",
        "25% 50% fit-content",
        "300 fit-content",
        "200 400 fit-content",
        "128.5",
        "45%",
        "45% large",
        "33.3% 66.6% large",
        "100%",
        "300 500 large",
        "45% medium large",
        "45% 100%",
        // A point height before a share: a pill under a half-height sheet,
        // which a screen too short for it leaves out (the hosts journal it).
        "89 medium large",
        "89 200 45% 60% large",
        "300 45% large",
        "300 50% fit-content",
    ] {
        compile(value).unwrap_or_else(|e| panic!("{value:?}: {e}"));
    }
    // UIKit takes detents shortest to tallest. Each kind ascends, and
    // `large` goes last. A share before a point height is refused: the point
    // height is the taller on a small screen.
    for (value, word) in [
        ("medium 300", "300"),
        ("45% 89 large", "89"),
        ("89 medium 300 large", "300"),
        ("500 300", "300"),
        ("60% medium", "medium"),
        ("50% medium", "medium"),
        ("large medium", "medium"),
        ("large 300", "300"),
        // `100%` is `large`: the same height, so one of them.
        ("100% large", "large"),
        ("45% 100% large", "large"),
        ("500 300 fit-content", "300"),
    ] {
        let error = compile(value).unwrap_err().to_string();
        assert!(
            error.contains("lower-attr-value")
                && error.contains(&format!("given \"{word}\" in \"{value}\""))
                && error.contains("shortest to tallest"),
            "{value}: {error}"
        );
    }
    for (value, word) in [
        ("content", "content"),
        ("fit-content huge", "huge"),
        ("0", "0"),
        ("-40", "-40"),
        ("300px", "300px"),
        ("NaN", "NaN"),
        ("inf", "inf"),
        ("0%", "0%"),
        ("-45%", "-45%"),
        ("150%", "150%"),
        ("%", "%"),
        ("NaN%", "NaN%"),
        ("45 %", "%"),
        ("fit-content 300", "fit-content 300"),
        ("fit-content medium", "fit-content medium"),
        ("medium fit-content large", "medium fit-content large"),
        ("large fit-content", "large fit-content"),
        ("100% fit-content", "100% fit-content"),
        ("45% 100% fit-content", "45% 100% fit-content"),
        ("fit-content fit-content", "fit-content fit-content"),
        (
            "medium fit-content fit-content",
            "medium fit-content fit-content",
        ),
    ] {
        let error = compile(value).unwrap_err().to_string();
        assert!(
            error.contains("lower-attr-value") && error.contains(&format!("given \"{word}\"")),
            "{value}: {error}"
        );
    }
}

/// A sheet's grabber is the author's to say, `visible` or `hidden`, else
/// the platform's (`auto`); any other word is refused.
#[test]
fn the_grabber_words_lower_and_others_are_refused() {
    let compile = |value: &str| {
        contract::compile(&format!(
            "component App\n  view\n    column navigationKey=\"a\" navigationPresentation=\"modal\" navigationGrabber=\"{value}\"\n"
        ))
    };
    for value in ["visible", "hidden", "auto"] {
        compile(value).unwrap_or_else(|e| panic!("{value:?}: {e}"));
    }
    for value in ["", "true", "shown"] {
        let error = compile(value).unwrap_err().to_string();
        assert!(
            error.contains("lower-attr-value") && error.contains("`navigationGrabber` takes"),
            "{value}: {error}"
        );
    }
}

/// A stack whose routes are sheets: `route` on each route, `inner` on a box
/// inside it.
fn sheet(route: &str, inner: &str) -> String {
    format!(
        "routes nav\n  home \"/\"\n    menu \"/menu\"\ncomponent App\n  state detents: string = \"medium large\"\n  view\n    main navigationKey=`${{top(nav).id}}` navigationBack=\"back\"\n      for e in stack(nav) key=e.id\n        column navigationKey=`${{e.id}}` navigationPresentation=\"modal\" {route}\n          column {inner}\n            text e.name\n"
    )
}

/// An initial detent belongs to the sheet's list. With no list, a route
/// opens large and a dialog fits its contents.
#[test]
fn the_initial_detent_is_one_of_the_sheets_heights() {
    let compile = |route: &str| contract::compile(&sheet(route, ""));
    for route in [
        "navigationDetent=\"medium large\" navigationInitialDetent=\"large\"",
        "navigationDetent=\"medium large\" navigationInitialDetent=\"medium\"",
        "navigationDetent=\"300 500 large\" navigationInitialDetent=\"500\"",
        "navigationInitialDetent=\"large\"",
        "navigationDetent=\"\" navigationInitialDetent=\"large\"",
        "navigationDetent=(detents) navigationInitialDetent=\"medium\"",
        "navigationDetent=\"medium large\" navigationInitialDetent=\"\"",
    ] {
        compile(route).unwrap_or_else(|e| panic!("{route:?}: {e}"));
    }
    for (route, says) in [
        (
            "navigationDetent=\"medium large\" navigationInitialDetent=\"45%\"",
            "`navigationDetent=\"medium large\"`",
        ),
        ("navigationInitialDetent=\"medium\"", "`large` alone"),
    ] {
        let error = compile(route).unwrap_err().to_string();
        assert!(
            error.contains("lower-attr-value")
                && error.contains("is not one of this sheet's heights")
                && error.contains(says),
            "{route}: {error}"
        );
    }
    for value in ["tall", "medium large", "0"] {
        let error = compile(&format!(
            "navigationDetent=\"medium large\" navigationInitialDetent=\"{value}\""
        ))
        .unwrap_err()
        .to_string();
        assert!(
            error.contains("`navigationInitialDetent` takes one word"),
            "{value:?}: {error}"
        );
    }
    let dialog = |attrs| {
        contract::compile(&format!(
            "component App\n  view\n    dialog id=\"form\" {attrs}\n      text \"Form\"\n"
        ))
    };
    dialog("navigationDetent=\"medium large\" navigationInitialDetent=\"large\"").unwrap();
    dialog("navigationInitialDetent=\"fit-content\"").unwrap();
    assert!(dialog("navigationInitialDetent=\"large\"")
        .unwrap_err()
        .to_string()
        .contains("`fit-content` alone"));
    // A box inside a route and a keyed element outside a navigation root.
    for src in [
        sheet("navigationDetent=\"medium large\"", "navigationInitialDetent=\"large\""),
        "component App\n  view\n    column\n      column navigationKey=\"sheet\" navigationPresentation=\"modal\" navigationDetent=\"medium large\" navigationInitialDetent=\"large\"\n        text \"Sheet\"\n".into(),
    ] {
        let error = contract::compile(&src).unwrap_err().to_string();
        assert!(
            error.contains("`navigationInitialDetent` is read only on a route"),
            "{error}"
        );
    }
}

/// A selected detent is one of the sheet's heights, as an initial one is, and only a route says
/// one (LLP 1123 D7).
#[test]
fn the_selected_detent_is_one_of_the_sheets_heights() {
    let compile = |route: &str| contract::compile(&sheet(route, ""));
    for route in [
        "navigationDetent=\"medium large\" navigationSelectedDetent=\"large\"",
        "navigationDetent=\"medium large\" navigationSelectedDetent=(detents)",
        "navigationSelectedDetent=\"large\"",
        "navigationDetent=\"medium large\" navigationInitialDetent=\"medium\" navigationSelectedDetent=\"large\"",
    ] {
        compile(route).unwrap_or_else(|e| panic!("{route:?}: {e}"));
    }
    let error = compile("navigationDetent=\"medium large\" navigationSelectedDetent=\"300\"")
        .unwrap_err()
        .to_string();
    assert!(
        error.contains("`navigationSelectedDetent=\"300\"` is not one of this sheet's heights"),
        "{error}"
    );
    let error = contract::compile(
        "component App\n  view\n    dialog id=\"form\" navigationSelectedDetent=\"fit-content\"\n      text \"Form\"\n",
    )
    .unwrap_err()
    .to_string();
    assert!(
        error.contains("`navigationSelectedDetent` is read only on a route."),
        "{error}"
    );
}

/// A route hears the detent its sheet rests at, `detentchange`, with the word of its
/// `navigationDetent`; nothing else rests at a detent, so elsewhere it is refused.
#[test]
fn a_route_hears_its_sheets_detent() {
    let app = |route: &str, inner: &str| {
        sheet(route, inner).replace(
            "  view\n",
            "  state at: string = \"\"\n  action rested(detent: string)\n    at = detent\n  view\n",
        )
    };
    contract::compile(&app(
        "navigationDetent=\"89 medium large\" detentchange=rested",
        "",
    ))
    .unwrap_or_else(|e| panic!("{e}"));
    let error = contract::compile(&app(
        "navigationDetent=\"medium large\"",
        "detentchange=rested",
    ))
    .unwrap_err()
    .to_string();
    assert!(
        error.contains("`detentchange` is heard only on a route"),
        "{error}"
    );
    let error = contract::compile(
        &app("navigationDetent=\"medium large\" detentchange=rested", "")
            .replace("action rested(detent: string)", "action rested()")
            .replace("at = detent", "at = \"moved\""),
    )
    .unwrap_err()
    .to_string();
    assert!(error.contains("detent"), "{error}");
}

/// A sheet's edge attachment, its scroll expansion and its sizing are words of their own; any
/// other word is refused (LLP 1123 D7).
#[test]
fn the_sheet_choices_take_their_words() {
    let compile = |attr: &str| {
        contract::compile(&format!(
            "component App\n  view\n    column navigationKey=\"a\" navigationPresentation=\"modal\" {attr}\n"
        ))
    };
    for (name, good, bad) in [
        (
            "navigationEdgeAttachedInCompactHeight",
            &["true", "false"][..],
            &["yes", ""][..],
        ),
        ("navigationScrollExpands", &["true", "false"], &["auto", ""]),
        (
            "navigationWidthFollowsPreferredContentSize",
            &["true", "false"],
            &["preferred", ""],
        ),
        (
            "navigationSizing",
            &["page", "form", "automatic"],
            &["fitted", "full", ""],
        ),
    ] {
        for value in good {
            compile(&format!("{name}=\"{value}\""))
                .unwrap_or_else(|e| panic!("{name}={value:?}: {e}"));
        }
        for value in bad {
            let error = compile(&format!("{name}=\"{value}\""))
                .unwrap_err()
                .to_string();
            assert!(
                error.contains("lower-attr-value") && error.contains(&format!("`{name}` takes")),
                "{name}={value:?}: {error}"
            );
        }
    }
}

/// An undimmed detent is one of the sheet's heights, on a route (LLP 1123 D7).
#[test]
fn the_undimmed_detent_is_one_of_the_sheets_heights() {
    let compile = |route: &str| contract::compile(&sheet(route, ""));
    compile("navigationDetent=\"medium large\" navigationUndimmedDetent=\"medium\"").unwrap();
    let error = compile("navigationDetent=\"medium large\" navigationUndimmedDetent=\"300\"")
        .unwrap_err()
        .to_string();
    assert!(
        error.contains("`navigationUndimmedDetent=\"300\"` is not one of this sheet's heights"),
        "{error}"
    );
}
