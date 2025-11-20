use super::{Lesson, Topic};

pub fn lesson() -> Lesson {
    #[derive(Debug)]
    enum ApiResponse {
        Ok(String),
        NotFound,
        ServerError(u16),
    }

    fn format_response(response: ApiResponse) -> String {
        match response {
            ApiResponse::Ok(body) => format!("Antwort: {body}"),
            ApiResponse::NotFound => "Ressource fehlt".to_string(),
            ApiResponse::ServerError(code) if code >= 500 => {
                format!("Fehler {code}: Bitte später erneut versuchen")
            }
            ApiResponse::ServerError(code) => format!("Fehler {code}: Prüfe Anfrage"),
        }
    }

    let summary = "Pattern Matching erlaubt präzise Fallunterscheidungen über Enums und Strukturen.\
    \nGuards und Destrukturierung machen komplexe Kontrolle klar lesbar.";

    let code_sample = r#"#[derive(Debug)]
enum ApiResponse {
    Ok(String),
    NotFound,
    ServerError(u16),
}

fn format_response(response: ApiResponse) -> String {
    match response {
        ApiResponse::Ok(body) => format!("Antwort: {body}"),
        ApiResponse::NotFound => "Ressource fehlt".to_string(),
        ApiResponse::ServerError(code) if code >= 500 => format!("Fehler {code}: Bitte später erneut versuchen"),
        ApiResponse::ServerError(code) => format!("Fehler {code}: Prüfe Anfrage"),
    }
}
"#;

    let _ = format_response(ApiResponse::Ok("alles gut".into()));

    Lesson {
        topic: Topic::PatternMatching,
        summary,
        code_sample,
    }
}
