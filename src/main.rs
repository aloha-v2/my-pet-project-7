use std::fs::{self, File};
use std::io::{self, Write};

// создание файла и запись в него
fn save_note(text: &str) -> io::Result<()> {
    let mut file = File::create("notes.txt")?;
    file.write_all(text.as_bytes())?;
    Ok(())
}

// чтение содержмого в файлк notes.txt
fn read_file() -> io::Result<()> {
    let content = fs::read_to_string("notes.txt")?;
    println!("содержимое файла notes.txt:\n{}", content);
    Ok(())
}

// удаление файла заметок
fn delete_file(answer: &str) -> io::Result<()> {
    match answer.trim().to_lowercase().as_str() {
        "y" => {
            fs::remove_file("notes.txt")?;
            println!("файл удален");
            Ok(())
        },
        "n" => {
            println!("файл не будет удален");
            Ok(())
        },
        _ => { 
            println!("введите y или n");
            Ok(())
        },
    }
}

fn main() -> io::Result<()> {
    let mut text = String::new();
    let mut answer = String::new();

    println!("Введите заметку для добавления: ");
    io::stdin().read_line(&mut text)?;

    save_note(&text)?;
    read_file()?;

    println!("Удалить файл заметок? (y/n): ");
    io::stdin().read_line(&mut answer)?;
    delete_file(&answer)?;

    Ok(())
}