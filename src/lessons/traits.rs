use super::{Lesson, Topic};

pub fn lesson() -> Lesson {
    trait Greeter {
        fn greet(&self) -> String;
    }

    struct ConsoleGreeter {
        name: String,
    }

    impl Greeter for ConsoleGreeter {
        fn greet(&self) -> String {
            format!("Hallo, {}!", self.name)
        }
    }

    let summary = "Traits definieren gemeinsame Schnittstellen.\
    \nImplementierungen können auf unterschiedliche Typen angewendet werden und ermöglichen Polymorphismus.";

    let code_sample = r#"trait Greeter {
    fn greet(&self) -> String;
}

struct ConsoleGreeter {
    name: String,
}

impl Greeter for ConsoleGreeter {
    fn greet(&self) -> String {
        format!("Hallo, {}!", self.name)
    }
}

let greeter = ConsoleGreeter { name: "Rustacean".into() };
println!("{}", greeter.greet());
"#;

    let greeter = ConsoleGreeter {
        name: String::from("Rustacean"),
    };
    let _ = greeter.greet();

    Lesson {
        topic: Topic::Traits,
        summary,
        code_sample,
    }
}
