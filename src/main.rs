use colored::Colorize;
use rand::random_range;
use std::cmp;
use std::io::{self, Write};
enum Command {
    ActionOne,
    ActionTwo,
    ActionQuit,
    ActionInvalid,
}

enum InputError {
    InvalidInput,
}

fn check_command(num: u8) -> Command {
    match num {
        1 => Command::ActionOne,
        2 => Command::ActionTwo,
        0 => Command::ActionQuit,
        _ => Command::ActionInvalid,
    }
}
fn main() {
    println!("{}", "Привет это игра угадай число\nЯ загадываю число от 0-100 тебе нужно отгадать что за число загадано".bold().magenta());
    println!(
        "Есть два режима:\n1 - бесконечный режим\n2 - режим с количеством попыток(ты сам их задаешь)\n0 - выход из программы"
    );
    loop {
        print!("{}", "Выбор режима: ".bright_cyan());
        io::stdout().flush().unwrap();
        match user_input() {
            Ok(num) => {
                let command = check_command(num);
                match command {
                    Command::ActionOne => {
                        println!(
                            "{}",
                            "Ты выбрал бесконечный режим"
                                .truecolor(255, 127, 0)
                                .italic()
                        );
                        inf_game();
                    }
                    Command::ActionTwo => {
                        println!(
                            "{}",
                            "Ты выбрал режим с попытками"
                                .truecolor(0, 127, 255)
                                .italic()
                        );
                        try_game();
                    }
                    Command::ActionQuit => {
                        println!("{}", "Выход из программы...".green());
                        break;
                    }
                    Command::ActionInvalid => println!(
                        "{}\n{}",
                        "Неизвестная команда".bold().red(),
                        "Команды:\n1 - бесконечный режим\n2 - режим с количеством попыток(ты сам их задаешь)\n0 - выход из программы"
                    ),
                }
            }
            Err(InputError::InvalidInput) => {
                println!("{}", "Ошибка ввода".bold().red())
            }
        }
    }
    println!("{}", "До новых встреч!!!!!".green().italic());

    let _ = user_input();
}

fn user_input() -> Result<u8, InputError> {
    let mut num = String::new();
    io::stdin().read_line(&mut num).expect("Ошибка ввода");
    match num.trim().parse::<u8>() {
        Ok(num) => Ok(num),
        Err(_) => Err(InputError::InvalidInput),
    }
}

fn inf_game() {
    loop {
        let guessing_num = random_range(0..=100) as u8;
        loop {
            print!("{}", "Я загадал число ? - ".truecolor(255, 127, 0).italic());
            io::stdout().flush().unwrap();
            match user_input() {
                Ok(num) => match guessing_num.cmp(&num) {
                    cmp::Ordering::Less => println!("{} {num}", "Загаданное число меньше".yellow()),
                    cmp::Ordering::Greater => {
                        println!("{} {num}", "Загаданное число больше".yellow())
                    }
                    cmp::Ordering::Equal => {
                        println!(
                            "{} {guessing_num} {} {num}",
                            "Правильно загаданное число".green().bold(),
                            "ваше число".truecolor(255, 127, 0).italic()
                        );
                        loop {
                            println!("Хотите продолжить?\n1 - да\n0 - нет");
                            print!("{}", "Ваш выбор - ".truecolor(255, 127, 0).italic());
                            io::stdout().flush().unwrap();
                            match user_input() {
                                Ok(num) => {
                                    let command = check_command(num);
                                    match command {
                                        Command::ActionOne => break,
                                        Command::ActionQuit => return,
                                        _ => println!("{}", "Неверная команда".red().bold()),
                                    }
                                }
                                Err(InputError::InvalidInput) => {
                                    println!("{}", "Ошибка ввода".red().bold())
                                }
                            }
                        }
                        break;
                    }
                },
                Err(InputError::InvalidInput) => {
                    println!("{}", "Ошибка ввода".red().bold())
                }
            }
        }
    }
}

fn try_game() {
    'main: loop {
        print!(
            "{}",
            "Введи число попыток - ".truecolor(0, 127, 255).italic()
        );
        io::stdout().flush().unwrap();
        match user_input() {
            Ok(num) => {
                let mut count_tries = num;
                let backup = count_tries;
                'second: loop {
                    let guessing_num = random_range(0..=100) as u8;
                    loop {
                        if count_tries > 0 {
                            print!("{}", "Я загадал число ? - ".truecolor(0, 127, 255).italic());
                            io::stdout().flush().unwrap();
                            match user_input() {
                                Ok(num) => match guessing_num.cmp(&num) {
                                    cmp::Ordering::Less => {
                                        println!("{} {num}", "Загаданное число меньше".yellow());
                                        count_tries -= 1;
                                        if count_tries <= backup / 2 {
                                            println!("{} {count_tries}", "Число попыток =".red())
                                        } else {
                                            println!(
                                                "{} {count_tries}",
                                                "Число попыток =".truecolor(0, 127, 255).italic()
                                            )
                                        }
                                    }
                                    cmp::Ordering::Greater => {
                                        println!("{} {num}", "Загаданное число больше".yellow());
                                        count_tries -= 1;
                                        if count_tries <= backup / 2 {
                                            println!("{} {count_tries}", "Число попыток =".red())
                                        }
                                        else {
                                            println!(
                                                "{} {count_tries}",
                                                "Число попыток =".truecolor(0, 127, 255).italic()
                                            )
                                        }
                                    }
                                    cmp::Ordering::Equal => {
                                        println!(
                                            "{} {guessing_num} {} {num}",
                                            "Правильно загаданное число".green().bold(),
                                            "ваше число".truecolor(255, 127, 0).italic()
                                        );
                                        loop {
                                            println!(
                                                "Хотите продолжить?\n1 - выбрать другое число попыток\n2 - оставить то же число попыток\n0 - выход из режима"
                                            );
                                            print!(
                                                "{}",
                                                "Ваш выбор - ".truecolor(0, 127, 255).italic()
                                            );
                                            io::stdout().flush().unwrap();
                                            match user_input() {
                                                Ok(num) => {
                                                    let command = check_command(num);
                                                    match command {
                                                        Command::ActionOne => continue 'main,
                                                        Command::ActionTwo => {
                                                            count_tries = backup;
                                                            continue 'second;
                                                        }
                                                        Command::ActionQuit => return,
                                                        _ => println!(
                                                            "{}",
                                                            "Неверная команда".red().bold()
                                                        ),
                                                    }
                                                }
                                                Err(InputError::InvalidInput) => {
                                                    println!("{}", "Ошибка ввода".red().bold())
                                                }
                                            }
                                        }
                                    }
                                },
                                Err(InputError::InvalidInput) => {
                                    println!("{}", "Ошибка ввода".red().bold())
                                }
                            }
                        } else {
                            println!("{} {guessing_num}", "Загаданное число -".green().italic());
                            loop {
                                println!(
                                    "Хотите продолжить?\n1 - выбрать другое число попыток\n2 - оставить то же число попыток\n0 - выход из режима"
                                );
                                print!("{}", "Ваш выбор - ".truecolor(0, 127, 255).italic());
                                io::stdout().flush().unwrap();
                                match user_input() {
                                    Ok(num) => {
                                        let command = check_command(num);
                                        match command {
                                            Command::ActionOne => continue 'main,
                                            Command::ActionTwo => {
                                                count_tries = backup;
                                                continue 'second;
                                            }
                                            Command::ActionQuit => return,
                                            _ => println!("{}", "Неверная команда".red().bold()),
                                        }
                                    }
                                    Err(InputError::InvalidInput) => {
                                        println!("{}", "Ошибка ввода".red().bold())
                                    }
                                }
                            }
                        }
                    }
                }
            }
            Err(InputError::InvalidInput) => println!("{}", "Ошибка ввода".red().bold()),
        }
    }
}
