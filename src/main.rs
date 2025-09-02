use serde::Deserialize;
use std::fs::File;
use std::io::{self, BufReader};
use std::path::Path;

#[derive(Debug, Deserialize)]
struct Option {
    label: String,
    text: String,
}

#[derive(Debug, Deserialize)]
struct Question {
    question_number: u32,
    question: String,
    options: Vec<Option>,
    correct_answer_label: String,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = Path::new("examp.json");
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let questions: Vec<Question> = serde_json::from_reader(reader)?;

    let mut score = 0;
    let total_questions = questions.len();

    for question in questions {
        println!(
            "Question {}: {}",
            question.question_number, question.question
        );
        for option in &question.options {
            println!("{}. {}", option.label, option.text);
        }

        let mut user_answer = String::new();
        println!("Your answer: ");
        io::stdin().read_line(&mut user_answer)?;

        if user_answer
            .trim()
            .eq_ignore_ascii_case(&question.correct_answer_label)
        {
            println!("Correct!");
            score += 1;
        } else {
            println!(
                "Incorrect. The correct answer was: {}",
                question.correct_answer_label
            );
        }
        println!();
    }

    println!("Exam finished!");
    println!("Your score: {}/{}", score, total_questions);

    Ok(())
}
