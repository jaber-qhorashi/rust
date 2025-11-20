use super::{Lesson, Topic};
use std::sync::{Arc, Mutex};
use std::thread;

pub fn lesson() -> Lesson {
    fn parallel_sum(numbers: Vec<i32>) -> i32 {
        let shared = Arc::new(Mutex::new(0));

        let handles: Vec<_> = numbers
            .chunks(2)
            .map(|chunk| {
                let shared_total = Arc::clone(&shared);
                let values = chunk.to_vec();
                thread::spawn(move || {
                    let partial: i32 = values.iter().sum();
                    let mut guard = shared_total.lock().expect("mutex poisoned");
                    *guard += partial;
                })
            })
            .collect();

        for handle in handles {
            handle.join().expect("thread panicked");
        }

        *shared.lock().expect("mutex poisoned")
    }

    let summary = "Mit Threads und Synchronisations-Primitiven wie Arc<Mutex<T>> lassen sich Daten sicher teilen.\
    \nJoin-Handles garantieren, dass die Arbeit abgeschlossen wird.";

    let code_sample = r#"fn parallel_sum(numbers: Vec<i32>) -> i32 {
    let shared = Arc::new(Mutex::new(0));

    let handles: Vec<_> = numbers
        .chunks(2)
        .map(|chunk| {
            let shared_total = Arc::clone(&shared);
            let values = chunk.to_vec();
            thread::spawn(move || {
                let partial: i32 = values.iter().sum();
                let mut guard = shared_total.lock().expect("mutex poisoned");
                *guard += partial;
            })
        })
        .collect();

    for handle in handles {
        handle.join().expect("thread panicked");
    }

    *shared.lock().expect("mutex poisoned")
}
"#;

    let _ = parallel_sum(vec![1, 2, 3, 4]);

    Lesson {
        topic: Topic::Concurrency,
        summary,
        code_sample,
    }
}
