use std::fmt::{Display, Formatter};

pub mod borrowing;
pub mod concurrency;
pub mod error_handling;
pub mod lifetimes;
pub mod ownership;
pub mod pattern_matching;
pub mod traits;

#[derive(Clone, Copy, Debug)]
pub enum Topic {
    Ownership,
    Borrowing,
    Lifetimes,
    Traits,
    PatternMatching,
    ErrorHandling,
    Concurrency,
}

impl Topic {
    pub fn all() -> &'static [Topic] {
        use Topic::*;
        &[
            Ownership,
            Borrowing,
            Lifetimes,
            Traits,
            PatternMatching,
            ErrorHandling,
            Concurrency,
        ]
    }
}

impl Display for Topic {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let name = match self {
            Topic::Ownership => "ownership",
            Topic::Borrowing => "borrowing",
            Topic::Lifetimes => "lifetimes",
            Topic::Traits => "traits",
            Topic::PatternMatching => "pattern-matching",
            Topic::ErrorHandling => "error-handling",
            Topic::Concurrency => "concurrency",
        };

        write!(f, "{name}")
    }
}

#[derive(Debug)]
pub struct Lesson {
    pub topic: Topic,
    pub summary: &'static str,
    pub code_sample: &'static str,
}

impl Lesson {
    pub fn explain(&self) -> String {
        format!(
            "\n== {} ==\n{}\n\nBeispiel:\n{}\n",
            self.topic, self.summary, self.code_sample
        )
    }
}

pub fn list_topics() -> impl Iterator<Item = Topic> {
    Topic::all().iter().copied()
}

pub fn find_lesson(name: &str) -> Option<Lesson> {
    let normalized = name.replace('_', "-").to_lowercase();

    let topic = Topic::all()
        .iter()
        .find(|topic| topic.to_string() == normalized)?;

    Some(match topic {
        Topic::Ownership => ownership::lesson(),
        Topic::Borrowing => borrowing::lesson(),
        Topic::Lifetimes => lifetimes::lesson(),
        Topic::Traits => traits::lesson(),
        Topic::PatternMatching => pattern_matching::lesson(),
        Topic::ErrorHandling => error_handling::lesson(),
        Topic::Concurrency => concurrency::lesson(),
    })
}
