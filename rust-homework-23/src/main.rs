use std::io::{self, Write};

// Читаем строку и убираем перенос после Enter.
fn input(prompt: &str) -> io::Result<String> {
    print!("{prompt}");
    io::stdout().flush()?;
    let mut value = String::new();
    if io::stdin().read_line(&mut value)? == 0 {
        return Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "Ввод завершён",
        ));
    }
    Ok(value.trim().to_owned())
}

// Повторяем запрос, пока не получим неотрицательное конечное число.
fn number(prompt: &str) -> io::Result<f64> {
    loop {
        let value = input(prompt)?;
        match value.replace(',', ".").parse::<f64>() {
            Ok(n) if n.is_finite() && n >= 0.0 => return Ok(n),
            _ => println!("Введите неотрицательное число."),
        }
    }
}

fn main() -> io::Result<()> {
    println!("Домашнее задание №23 — выберите задачу:");
    println!("1. Визитка\n2. Зарплата\n3. Пароль Wi-Fi\n4. Вход\n5. Скидка");
    println!("6. Футбольные очки\n7. Топливо\n8. Магазин\n9. Список дел\n10. Продажи");

    match input("Номер задачи: ")?.as_str() {
        "1" => {
            let name = input("Имя: ")?;
            let surname = input("Фамилия: ")?;
            let age = input("Возраст: ")?;
            println!("Имя: {name}\nФамилия: {surname}\nВозраст: {age}");
        }
        "2" => {
            let daily_salary = number("Зарплата за день: ")?;
            let days = number("Количество дней: ")?;
            println!("{}", daily_salary * days);
        }
        "3" => {
            let password = input("Пароль: ")?;
            if password.chars().count() >= 8 {
                println!("Валидный пароль");
            } else {
                println!("Пароль должен содержать не менее 8 символов");
            }
        }
        "4" => {
            let login = input("Логин: ")?;
            let password = input("Пароль: ")?;
            if login == "admin" && password == "1234" {
                println!("Вход выполнен успешно");
            } else {
                println!("Неверный логин или пароль");
            }
        }
        "5" => {
            let price = number("Цена: ")?;
            let result = if price > 10_000.0 { price * 0.9 } else { price };
            println!("{result}");
        }
        "6" => {
            let wins = number("Количество побед: ")?;
            let draws = number("Количество ничьих: ")?;
            println!("{}", wins * 3.0 + draws);
        }
        "7" => {
            let distance = number("Расстояние в километрах: ")?;
            let consumption = number("Расход в литрах на 100 км: ")?;
            println!("{}", distance * consumption / 100.0);
        }
        "8" => {
            let price = number("Цена товара: ")?;
            let quantity = number("Количество: ")?;
            println!("{}", price * quantity);
        }
        "9" => {
            let tasks = ["Python", "React", "Sport", "Read", "Sleep"];
            for task in tasks {
                println!("{task}");
            }
        }
        "10" => {
            let sales = [12_000, 15_000, 8_000, 22_000];
            let mut total = 0;
            for sale in sales {
                total += sale;
            }
            println!("{total}");
        }
        _ => println!("Нет такой задачи. Запустите программу снова и выберите число от 1 до 10."),
    }
    Ok(())
}
