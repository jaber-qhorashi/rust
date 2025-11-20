use super::{Lesson, Topic};

#[derive(Debug)]
pub enum ConfigError {
    MissingKey,
    ParseFailed(String),
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConfigError::MissingKey => write!(f, "Pflichtwert fehlt"),
            ConfigError::ParseFailed(v) => write!(f, "Konnte '{v}' nicht parsen"),
        }
    }
}

impl std::error::Error for ConfigError {}

pub fn lesson() -> Lesson {
    fn read_port(value: Option<&str>) -> Result<u16, ConfigError> {
        let raw = value.ok_or(ConfigError::MissingKey)?;
        raw.parse::<u16>()
            .map_err(|_| ConfigError::ParseFailed(raw.to_string()))
    }

    let summary = "Fehler werden über Result<T, E> propagiert.\
    \nMit '?' lässt sich Fehlerweitergabe ausdrücken, eigene Fehler-Typen bleiben klar typisiert.";

    let code_sample = r#"fn read_port(value: Option<&str>) -> Result<u16, ConfigError> {
    let raw = value.ok_or(ConfigError::MissingKey)?;
    raw.parse::<u16>()
        .map_err(|_| ConfigError::ParseFailed(raw.to_string()))
}

match read_port(Some("8080")) {
    Ok(port) => println!("Port: {port}"),
    Err(e) => eprintln!("Fehler: {e}"),
}
"#;

    let _ = read_port(Some("8080"));
    let _ = read_port(None::<&str>);

    Lesson {
        topic: Topic::ErrorHandling,
        summary,
        code_sample,
    }
}
