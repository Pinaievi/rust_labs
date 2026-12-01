pub struct Customer {
    pub full_name: String,
    pub phone: String,
    pub passport: String,
}

pub struct Car {
    pub brand: String,
    pub model: String,
    pub equipment: String,
    pub base_price: u64,
}

pub struct SaleRecord {
    pub customer: Customer,
    pub car: Car,
    pub client_type: &'static str,
    pub final_price: u64,
    pub payment_terms: String,
    pub insurance: &'static str,
    pub service: &'static str,
}

impl SaleRecord {
    pub fn print(&self) {
        println!(
            "Покупець: {}, тел. {}, паспорт {}",
            self.customer.full_name, self.customer.phone, self.customer.passport
        );
        println!(
            "Авто: {} {}, комплектація {}",
            self.car.brand, self.car.model, self.car.equipment
        );
        println!("Тип клієнта: {}", self.client_type);
        println!("Базова ціна: {}$", self.car.base_price);
        println!("Кінцева ціна: {}$", self.final_price);
        println!("Порядок оплати: {}", self.payment_terms);
        println!("Страхування: {}", self.insurance);
        println!("Обслуговування: {}", self.service);
    }
}

pub struct Database {
    records: Vec<SaleRecord>,
}

impl Database {
    pub fn new() -> Self {
        Database {
            records: Vec::new(),
        }
    }

    pub fn add(&mut self, record: SaleRecord) {
        self.records.push(record);
    }

    pub fn print_all(&self) {
        if self.records.is_empty() {
            println!("База даних порожня.");
            return;
        }

        for (index, record) in self.records.iter().enumerate() {
            println!("--- Запис №{} ---", index + 1);
            record.print();
        }
    }
}
