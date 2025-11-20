mod lessons;

use lessons::{find_lesson, list_topics};
use std::env;

fn print_usage() {
    println!("Rust Lern-App");
    println!("Nutzung: \n  rust <list|show|demo> [thema]\n");
    println!("Verfügbare Themen:");
    for topic in list_topics() {
        println!("- {topic}");
    }
}

fn show_lesson(topic: &str) {
    match find_lesson(topic) {
        Some(lesson) => println!("{}", lesson.explain()),
        None => {
            eprintln!("Unbekanntes Thema: {topic}\n");
            print_usage();
        }
    }
}

fn run_demo(topic: &str) {
    match find_lesson(topic) {
        Some(lesson) => {
            println!("Demo zu {}", lesson.topic);
            println!("{}", lesson.explain());
            println!(
                "Hinweis: Die Beispiel-Funktionen werden im Code ausgeführt, damit du den Borrow-Checker zufriedenstellst.\n"
            );
        }
        None => {
            eprintln!("Unbekanntes Thema: {topic}\n");
            print_usage();
        }
    }
}

fn main() {
    let mut args = env::args().skip(1);
    let command = args.next();

    match command.as_deref() {
        Some("list") | None => print_usage(),
        Some("show") => match args.next() {
            Some(topic) => show_lesson(&topic),
            None => {
                eprintln!("Bitte ein Thema angeben.\n");
                print_usage();
            }
        },
        Some("demo") => match args.next() {
            Some(topic) => run_demo(&topic),
            None => {
                eprintln!("Bitte ein Thema angeben.\n");
                print_usage();
            }
        },
        Some(other) => {
            eprintln!("Unbekannter Befehl: {other}\n");
            print_usage();
        }
    }
}
