//! The pretend device on a small sign-up screen: render, press, fill, pick,
//! submit, saved state and roles.

use design_system_pretend_device::{Named, Screen, assert_has};
use dioxus::prelude::*;

const SAVED: &str = "localStorage.getItem('name')";

#[component]
fn SignUp() -> Element {
    let mut name = use_signal(String::new);
    let mut team = use_signal(|| "Bears".to_string());
    let mut done = use_signal(|| false);
    // What the device saved last time, read once at start.
    let saved = use_resource(|| async { document::eval(SAVED).join::<String>().await.ok() });
    rsx! {
        main {
            h1 { "Sign up" }
            if let Some(Some(saved)) = saved() {
                p { "Welcome back, {saved}" }
            }
            form {
                aria_label: "Sign up",
                onsubmit: move |_| {
                    document::eval(&format!("localStorage.setItem('name', '{name}')"));
                    done.set(true);
                },
                label { "Your name" input { name: "name", oninput: move |e| name.set(e.value()) } }
                label { r#for: "team", "Team" }
                select { id: "team", name: "team", onchange: move |e| team.set(e.value()),
                    option { "Bears" }
                    option { "Lions" }
                }
                button { r#type: "submit", "Save" }
            }
            button { aria_label: "Close", onclick: move |_| name.set(String::new()), "×" }
            div { hidden: true, button { "Secret" } }
            if done() {
                p { role: "status", "Saved {name} for {team}" }
            }
        }
    }
}

#[test]
fn renders_the_screen() {
    let screen = Screen::new(SignUp, (), &[]);
    assert_has(&screen.html(), &["<h1>Sign up</h1>", "Save"]);
    assert!(!screen.html().contains("Welcome back"));
}

#[test]
fn reads_roles_and_names() {
    let screen = Screen::new(SignUp, (), &[]);
    screen.assert_role("heading", "sign up");
    screen.assert_role("main", "");
    screen.assert_role("form", "Sign up");
    screen.assert_role("textbox", "Your name");
    screen.assert_role("combobox", "Team");
    screen.assert_role("button", "Save");
    screen.assert_role("button", "Close");
    assert!(screen.has_role("option", "Lions"));
    assert!(!screen.has_role("button", "Secret"), "hidden is left out");
    assert!(screen.roles().contains(&Named {
        role: "heading".into(),
        name: "Sign up".into()
    }));
}

#[test]
fn fills_picks_and_submits() {
    let mut screen = Screen::new(SignUp, (), &[]);
    screen.type_in("name", "Ada");
    screen.pick("team", "Lions");
    screen.submit("Save");
    screen.assert_role("status", "Saved Ada for Lions");
    assert!(screen.ran("localStorage.setItem('name', 'Ada')"));
    assert!(screen.ran_containing("setItem"));
    assert_eq!(screen.scripts().len(), 2);
}

#[test]
fn presses_by_words() {
    let mut screen = Screen::new(SignUp, (), &[]);
    screen.type_in("name", "Ada");
    screen.click("Close");
    screen.submit("Save");
    screen.assert_role("status", "Saved  for Bears");
}

#[test]
fn answers_from_saved_state() {
    let screen = Screen::new(SignUp, (), &[(SAVED.into(), "Ada".into())]);
    screen.assert_role("paragraph", "Welcome back, Ada");
}

#[test]
#[should_panic(expected = "nothing to click says \"Nope\"")]
fn names_what_it_could_press() {
    Screen::new(SignUp, (), &[]).click("Nope");
}

#[component]
fn Snack() -> Element {
    let mut fruit = use_signal(|| "apple");
    let mut extras = use_signal(Vec::<&str>::new);
    rsx! {
        for name in ["apple", "pear"] {
            input { r#type: "radio", name: "fruit", value: "{name}", onchange: move |_| fruit.set(name) }
        }
        for name in ["nuts", "honey"] {
            input {
                r#type: "checkbox",
                name: "extra",
                value: "{name}",
                onchange: move |e| {
                    extras.write().retain(|x| *x != name);
                    if e.checked() {
                        extras.write().push(name);
                    }
                },
            }
        }
        p { "{fruit} with {extras:?}" }
    }
}

#[test]
fn chooses_a_radio_button_and_ticks_a_checkbox_by_value() {
    let mut screen = Screen::new(Snack, (), &[]);
    screen.choose("fruit", "pear");
    screen.tick("extra", "honey", true);
    screen.assert_role("paragraph", "pear with [\"honey\"]");
    screen.tick("extra", "honey", false);
    screen.assert_role("paragraph", "pear with []");
}

#[test]
#[should_panic(expected = "nothing to change says \"fruit=plum\"")]
fn names_the_choice_it_could_not_find() {
    Screen::new(Snack, (), &[]).choose("fruit", "plum");
}
