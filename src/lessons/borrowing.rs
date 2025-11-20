use super::{Lesson, Topic};

pub fn lesson() -> Lesson {
    fn describe_slice(values: &[i32]) -> (usize, i32) {
        let count = values.len();
        let sum: i32 = values.iter().sum();
        (count, sum)
    }

    let summary = "Borrowing erlaubt zeitlich begrenzten Zugriff ohne Besitzübernahme.\
    \nImmutable Borrows (\"&T\") garantieren Lesekonsistenz, Mutable Borrows (\"&mut T\") erlauben gezielte Änderungen.";

    let code_sample = r#"fn describe_slice(values: &[i32]) -> (usize, i32) {
    let count = values.len();
    let sum: i32 = values.iter().sum();
    (count, sum)
}

let data = vec![5, 6, 7];
let (len, sum) = describe_slice(&data); // data bleibt besitzend
"#;

    let data = vec![5, 6, 7];
    let _ = describe_slice(&data);

    Lesson {
        topic: Topic::Borrowing,
        summary,
        code_sample,
    }
}
