mod creators;
mod database;
mod products;

use creators::{DealCreator, creator_for};
use database::{Car, Customer, Database};
use std::io::{self, Write};

fn ask(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout().flush().unwrap();

    let mut line = String::new();
    if io::stdin().read_line(&mut line).unwrap() == 0 {
        std::process::exit(0);
    }
    line.trim().to_string()
}

fn ask_text(prompt: &str) -> String {
    loop {
        let text = ask(prompt);
        if !text.is_empty() {
            return text;
        }
        println!("Поле не може бути порожнім.");
    }
}

fn ask_price(prompt: &str) -> u64 {
    loop {
        match ask(prompt).parse::<u64>() {
            Ok(price) if (1..=100_000_000).contains(&price) => return price,
            _ => println!("Введіть ціле число від 1 до 100000000."),
        }
    }
}

fn new_sale(creator: &dyn DealCreator, database: &mut Database) {
    let customer = Customer {
        full_name: ask_text("ПІБ покупця: "),
        phone: ask_text("Телефон: "),
        passport: ask_text("Паспорт: "),
    };

    let car = Car {
        brand: ask_text("Марка авто: "),
        model: ask_text("Модель: "),
        equipment: ask_text("Комплектація: "),
        base_price: ask_price("Базова ціна, $: "),
    };

    let record = creator.register_sale(customer, car);

    println!();
    println!("=== Документи оформлено ===");
    record.print();
    database.add(record);
}

fn main() {
    let mut database = Database::new();

    println!("Автосалон");

    loop {
        println!();
        println!("1 - оформити продаж, 2 - показати базу даних, 0 - вихід");

        match ask("Ваш вибір: ").as_str() {
            "1" => {
                println!("Тип клієнта: 1 - повна оплата, 2 - кредит, 3 - розтермінування");
                match creator_for(&ask("Оберіть тип: ")) {
                    Some(creator) => new_sale(creator.as_ref(), &mut database),
                    None => println!("Невідомий тип клієнта."),
                }
            }
            "2" => database.print_all(),
            "0" => break,
            _ => println!("Невідома команда."),
        }
    }
}
