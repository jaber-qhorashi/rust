use super::{Lesson, Topic};

pub fn lesson() -> Lesson {
    fn longest<'a>(first: &'a str, second: &'a str) -> &'a str {
        if first.len() >= second.len() {
            first
        } else {
            second
        }
    }

    let summary = "Lifetimes markieren, wie lange Referenzen gültig sind.\
    \nDer Compiler beweist so, dass keine Dangling References entstehen, ohne dass man Garbage Collection benötigt.";

    let code_sample = r#"fn longest<'a>(first: &'a str, second: &'a str) -> &'a str {
    if first.len() >= second.len() {
        first
    } else {
        second
    }
}

let a = String::from("Hallo");
let b = String::from("Welt!");
let result = longest(a.as_str(), b.as_str());
"#;

    let a = String::from("Hallo");
    let b = String::from("Welt!");
    let _ = longest(a.as_str(), b.as_str());

    Lesson {
        topic: Topic::Lifetimes,
        summary,
        code_sample,
    }
}
