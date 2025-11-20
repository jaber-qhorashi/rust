use super::{Lesson, Topic};

pub fn lesson() -> Lesson {
    fn move_vector(v: Vec<i32>) -> i32 {
        v.into_iter().sum()
    }

    let summary = "Ownership sorgt dafür, dass zu jedem Zeitpunkt genau ein Besitzer für Ressourcen existiert.\
    \nMove-Semantik verhindert doppelte Freigaben und erzwingt klare Besitzverhältnisse.";

    let code_sample = r#"fn move_vector(v: Vec<i32>) -> i32 {
    // v besitzt die Daten und gibt sie beim Return frei
    v.into_iter().sum()
}

let numbers = vec![1, 2, 3];
let sum = move_vector(numbers);
// numbers ist hier nicht mehr nutzbar (moved)"#;

    // Demonstration der Move-Semantik
    let numbers = vec![1, 2, 3];
    let _ = move_vector(numbers);

    Lesson {
        topic: Topic::Ownership,
        summary,
        code_sample,
    }
}
